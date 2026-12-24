//! macOS Flat Installer Package (`.pkg`, XAR 容器) 纯 Rust 解析器
//! - 解析 XAR 文件头（`xar!` 魔数 + zlib 压缩的 XML TOC）
//! - 提取 X.509 签名证书链（带 SHA-256 / SHA-1 / MD5 指纹）
//! - 解析 `Distribution`（产品标题、版本、最低 macOS、安装包选项）与组件 `PackageInfo`
//! - 检测并审计安装脚本（`preinstall` / `postinstall` inside gzip-cpio `Scripts`）并给出安全提示
//! - 按 TOC 统计载荷体积分布

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use base64::Engine;
use flate2::read::{GzDecoder, ZlibDecoder};
use roxmltree::{Document, Node};

use super::certs::parse_der_certificate;
use crate::model::{format_bytes, KeyValue, PackageInfo, SizeSegment};

const MAX_TOC_BYTES: usize = 16 << 20;
const MAX_XAR_ENTRY_BYTES: usize = 8 << 20;

#[derive(Clone)]
struct XarFileEntry {
    path: String,
    offset: u64,
    length: u64,
    extracted_size: u64,
    encoding: String,
}

/// 解析 macOS 扁平 `.pkg`（XAR）安装包
pub fn inspect_pkg_file(path: &Path, info: &mut PackageInfo) {
    let Ok(mut file) = File::open(path) else {
        info.warnings.push("无法打开 PKG 文件".to_string());
        return;
    };

    // 1. 读取 XAR 28 字节基础头
    let mut hdr = [0u8; 28];
    if file.read_exact(&mut hdr).is_err() || &hdr[0..4] != b"xar!" {
        info.warnings
            .push("非标准扁平 XAR PKG 格式（可能为旧式 Bundle PKG）".to_string());
        return;
    }
    let header_size = u16::from_be_bytes([hdr[4], hdr[5]]) as u64;
    let toc_comp_len = u64::from_be_bytes(hdr[8..16].try_into().unwrap_or([0; 8]));
    let toc_uncomp_len = u64::from_be_bytes(hdr[16..24].try_into().unwrap_or([0; 8]));

    if header_size < 28 || toc_comp_len == 0 || toc_uncomp_len as usize > MAX_TOC_BYTES {
        info.warnings.push("PKG XAR TOC 头长度异常".to_string());
        return;
    }

    // 2. 读取并 zlib 解压 TOC XML
    if file.seek(SeekFrom::Start(header_size)).is_err() {
        return;
    }
    let mut toc_comp = vec![0u8; toc_comp_len as usize];
    if file.read_exact(&mut toc_comp).is_err() {
        info.warnings.push("读取 XAR TOC 失败".to_string());
        return;
    }
    let mut toc_xml_bytes = Vec::with_capacity(toc_uncomp_len as usize);
    if ZlibDecoder::new(Cursor::new(&toc_comp))
        .take(MAX_TOC_BYTES as u64)
        .read_to_end(&mut toc_xml_bytes)
        .is_err()
    {
        info.warnings.push("解压 XAR TOC XML 失败".to_string());
        return;
    }
    let heap_start = header_size + toc_comp_len;
    let Ok(toc_xml) = std::str::from_utf8(&toc_xml_bytes) else {
        return;
    };
    let Ok(doc) = Document::parse(toc_xml) else {
        info.warnings.push("解析 XAR TOC XML 失败".to_string());
        return;
    };

    // 3. 提取签名证书（<signature> / <x-signature> 下的 X509Certificate Base64）
    let mut seen_sha = BTreeSet::new();
    for node in doc.descendants().filter(|n| n.is_element()) {
        if node.tag_name().name() == "X509Certificate" {
            if let Some(b64) = node.text() {
                let clean: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
                if let Ok(der) = base64::engine::general_purpose::STANDARD.decode(&clean) {
                    if let Some(mut cert) = parse_der_certificate(&der) {
                        cert.scheme = Some("XAR".to_string());
                        let key = cert.sha256.clone().unwrap_or_default();
                        if seen_sha.insert(key) {
                            info.certificates.push(cert);
                        }
                    }
                }
            }
        }
    }
    if !info.certificates.is_empty() {
        info.signature_schemes.push("XAR Code Signature".to_string());
        if info.publisher.is_none() {
            info.publisher = Some(info.certificates[0].subject.clone());
        }
    }

    // 4. 收集 XAR TOC 内全部文件条目
    let mut entries = Vec::new();
    if let Some(toc_node) = doc.descendants().find(|n| n.has_tag_name("toc")) {
        collect_xar_files(toc_node, "", &mut entries);
    }

    // 5. 解析 Distribution XML（产品包元数据与子包清单）
    let mut sub_pkgs = Vec::new();
    if let Some(dist_entry) = entries.iter().find(|e| e.path == "Distribution") {
        if let Some(bytes) = read_xar_entry(&mut file, heap_start, dist_entry) {
            if let Ok(text) = std::str::from_utf8(&bytes) {
                parse_distribution_xml(text, info, &mut sub_pkgs);
            }
        }
    }

    // 6. 解析所有 PackageInfo（组件包元数据）
    let mut total_install_kb = 0u64;
    let mut total_files = 0u64;
    let mut install_locs = BTreeSet::new();

    for e in entries.iter().filter(|e| {
        e.path == "PackageInfo" || e.path.ends_with("/PackageInfo")
    }) {
        if let Some(bytes) = read_xar_entry(&mut file, heap_start, e) {
            if let Ok(text) = std::str::from_utf8(&bytes) {
                parse_package_info_xml(
                    text,
                    info,
                    &mut total_install_kb,
                    &mut total_files,
                    &mut install_locs,
                );
            }
        }
    }

    if total_files > 0 {
        info.extra_fields.push(KeyValue {
            key: "Install Files".to_string(),
            value: format!("{total_files}"),
        });
    }
    if total_install_kb > 0 {
        info.extra_fields.push(KeyValue {
            key: "Unpacked Size".to_string(),
            value: format_bytes(total_install_kb.saturating_mul(1024)),
        });
    }
    if !install_locs.is_empty() {
        info.extra_fields.push(KeyValue {
            key: "Install Location".to_string(),
            value: install_locs.into_iter().collect::<Vec<_>>().join(", "),
        });
    }
    if !sub_pkgs.is_empty() {
        info.split_modules = sub_pkgs;
    }

    // 7. 审计 Scripts 归档（gzip-cpio 内的 preinstall / postinstall 等安装脚本）
    let mut script_names = Vec::new();
    for e in entries
        .iter()
        .filter(|e| e.path == "Scripts" || e.path.ends_with("/Scripts"))
    {
        if let Some(bytes) = read_xar_entry(&mut file, heap_start, e) {
            let names = list_gzip_cpio_names(&bytes);
            if names.is_empty() {
                script_names.push(e.path.clone());
            } else {
                for n in names {
                    let prefix = e.path.trim_end_matches("Scripts");
                    script_names.push(format!("{prefix}{n}"));
                }
            }
        }
    }
    if !script_names.is_empty() {
        info.push_tech_tag("Install Scripts");
        info.extra_fields.push(KeyValue {
            key: "Install Scripts".to_string(),
            value: script_names.join(", "),
        });
        info.warnings.push(format!(
            "检测到 {} 个安装脚本（{}），安装时可能以管理员权限执行任意命令",
            script_names.len(),
            script_names.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
        ));
    }

    // 8. 统计体积构成
    let mut acc: BTreeMap<&'static str, (&'static str, u64)> = BTreeMap::new();
    let mut total = 0u64;
    for e in &entries {
        if e.length == 0 {
            continue;
        }
        let lower = e.path.to_ascii_lowercase();
        let (k, l) = if lower.ends_with("payload") {
            ("binary", "Payload")
        } else if lower.ends_with("scripts") {
            ("native", "Install Scripts")
        } else if lower.contains("resources/") || lower.ends_with(".png") || lower.ends_with(".rtf") || lower.ends_with(".html") {
            ("resources", "Resources")
        } else {
            ("other", "Metadata / BOM")
        };
        let slot = acc.entry(k).or_insert((l, 0));
        slot.1 = slot.1.saturating_add(e.length);
        total = total.saturating_add(e.length);
    }
    if total > 0 {
        let mut segs: Vec<SizeSegment> = acc
            .into_iter()
            .filter(|(_, (_, b))| *b > 0)
            .map(|(k, (l, b))| SizeSegment {
                key: k.to_string(),
                label: l.to_string(),
                bytes: b,
                bytes_human: format_bytes(b),
                percent: (b as f64 * 100.0 / total as f64) as f32,
            })
            .collect();
        segs.sort_by(|a, b| b.bytes.cmp(&a.bytes));
        info.size_breakdown = segs;
    }

    if info.app_name.is_none() {
        info.app_name = info
            .package_id
            .as_deref()
            .and_then(|p| p.rsplit('.').next())
            .map(str::to_string);
    }
}

fn collect_xar_files(parent: Node<'_, '_>, prefix: &str, out: &mut Vec<XarFileEntry>) {
    for child in parent.children().filter(|n| n.has_tag_name("file")) {
        let name = child
            .children()
            .find(|n| n.has_tag_name("name"))
            .and_then(|n| n.text())
            .unwrap_or("");
        let ftype = child
            .children()
            .find(|n| n.has_tag_name("type"))
            .and_then(|n| n.text())
            .unwrap_or("file");
        let full = if prefix.is_empty() {
            name.to_string()
        } else {
            format!("{prefix}/{name}")
        };

        if ftype == "directory" {
            collect_xar_files(child, &full, out);
        } else if let Some(data_node) = child.children().find(|n| n.has_tag_name("data")) {
            let offset = child_text_u64(data_node, "offset").unwrap_or(0);
            let length = child_text_u64(data_node, "length").unwrap_or(0);
            let extracted_size = child_text_u64(data_node, "size").unwrap_or(length);
            let encoding = data_node
                .children()
                .find(|n| n.has_tag_name("encoding"))
                .and_then(|n| n.attribute("style"))
                .unwrap_or("application/octet-stream")
                .to_string();
            out.push(XarFileEntry {
                path: full,
                offset,
                length,
                extracted_size,
                encoding,
            });
        }
    }
}

fn child_text_u64(node: Node<'_, '_>, tag: &str) -> Option<u64> {
    node.children()
        .find(|n| n.has_tag_name(tag))
        .and_then(|n| n.text())
        .and_then(|t| t.trim().parse().ok())
}

fn read_xar_entry(file: &mut File, heap_start: u64, e: &XarFileEntry) -> Option<Vec<u8>> {
    if e.length == 0 || e.length as usize > MAX_XAR_ENTRY_BYTES {
        return None;
    }
    file.seek(SeekFrom::Start(heap_start + e.offset)).ok()?;
    let mut raw = vec![0u8; e.length as usize];
    file.read_exact(&mut raw).ok()?;
    if e.encoding.contains("zlib") {
        let mut out = Vec::with_capacity(e.extracted_size.min(MAX_XAR_ENTRY_BYTES as u64) as usize);
        ZlibDecoder::new(Cursor::new(&raw))
            .take(MAX_XAR_ENTRY_BYTES as u64)
            .read_to_end(&mut out)
            .ok()?;
        Some(out)
    } else if e.encoding.contains("gzip") {
        let mut out = Vec::new();
        GzDecoder::new(Cursor::new(&raw))
            .take(MAX_XAR_ENTRY_BYTES as u64)
            .read_to_end(&mut out)
            .ok()?;
        Some(out)
    } else {
        Some(raw)
    }
}

fn parse_distribution_xml(xml: &str, info: &mut PackageInfo, sub_pkgs: &mut Vec<String>) {
    let Ok(doc) = Document::parse(xml) else {
        return;
    };
    for node in doc.descendants().filter(|n| n.is_element()) {
        match node.tag_name().name() {
            "title" => {
                if info.app_name.is_none() {
                    if let Some(t) = node.text().map(str::trim).filter(|s| !s.is_empty()) {
                        info.app_name = Some(t.to_string());
                    }
                }
            }
            "product" => {
                if info.package_id.is_none() {
                    if let Some(id) = node.attribute("id") {
                        info.package_id = Some(id.to_string());
                    }
                }
                if info.version_name.is_none() {
                    if let Some(v) = node.attribute("version") {
                        info.version_name = Some(v.to_string());
                    }
                }
            }
            "options" => {
                if let Some(archs) = node.attribute("hostArchitectures") {
                    for a in archs.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                        if !info.architectures.iter().any(|x| x == a) {
                            info.architectures.push(a.to_string());
                        }
                    }
                }
            }
            "os-version" => {
                if info.min_os.is_none() {
                    if let Some(min) = node.attribute("min") {
                        info.min_os = Some(format!("macOS {min}"));
                    }
                }
            }
            "pkg-ref" => {
                if let Some(id) = node.attribute("id") {
                    if info.package_id.is_none() {
                        info.package_id = Some(id.to_string());
                    }
                    if let Some(ver) = node.attribute("version") {
                        if info.version_name.is_none() && !ver.is_empty() {
                            info.version_name = Some(ver.to_string());
                        }
                    }
                    if let Some(txt) = node.text().map(str::trim).filter(|s| !s.is_empty()) {
                        let clean = txt.trim_start_matches('#');
                        if !sub_pkgs.iter().any(|s| s == clean) {
                            sub_pkgs.push(clean.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn parse_package_info_xml(
    xml: &str,
    info: &mut PackageInfo,
    total_kb: &mut u64,
    total_files: &mut u64,
    install_locs: &mut BTreeSet<String>,
) {
    let Ok(doc) = Document::parse(xml) else {
        return;
    };
    let root = doc.root_element();
    if info.package_id.is_none() {
        info.package_id = root.attribute("identifier").map(str::to_string);
    }
    if info.version_name.is_none() {
        info.version_name = root.attribute("version").map(str::to_string);
    }
    if let Some(loc) = root.attribute("install-location") {
        if !loc.is_empty() {
            install_locs.insert(loc.to_string());
        }
    }
    if let Some(auth) = root.attribute("auth") {
        if auth == "root" {
            info.push_tech_tag("Requires Root");
        }
    }
    for node in root.descendants().filter(|n| n.is_element()) {
        if node.tag_name().name() == "payload" {
            if let Some(n) = node.attribute("numberOfFiles").and_then(|v| v.parse::<u64>().ok()) {
                *total_files = total_files.saturating_add(n);
            }
            if let Some(kb) = node.attribute("installKBytes").and_then(|v| v.parse::<u64>().ok()) {
                *total_kb = total_kb.saturating_add(kb);
            }
        }
    }
}

/// 从 macOS PKG 的 gzip 压缩 cpio (odc 070707 / newc 070701) 中枚举脚本文件名
fn list_gzip_cpio_names(bytes: &[u8]) -> Vec<String> {
    let mut cpio = Vec::new();
    let src: &[u8] = if bytes.starts_with(&[0x1f, 0x8b]) {
        if GzDecoder::new(Cursor::new(bytes))
            .take(4 << 20)
            .read_to_end(&mut cpio)
            .is_err()
        {
            return Vec::new();
        }
        &cpio
    } else {
        bytes
    };

    let mut names = Vec::new();
    let mut off = 0usize;
    while off + 76 <= src.len() {
        // Portable ASCII cpio (070707, macOS 默认格式)
        if &src[off..off + 6] == b"070707" {
            let namesize = parse_octal(&src[off + 59..off + 65]);
            let filesize = parse_octal(&src[off + 65..off + 76]);
            let name_start = off + 76;
            let name_end = name_start.saturating_add(namesize).min(src.len());
            let name = String::from_utf8_lossy(&src[name_start..name_end])
                .trim_end_matches('\0')
                .trim_start_matches("./")
                .to_string();
            off = name_end.saturating_add(filesize);
            if name == "TRAILER!!!" {
                break;
            }
            if !name.is_empty() && name != "." {
                names.push(name);
            }
        } else if &src[off..off + 6] == b"070701" || &src[off..off + 6] == b"070702" {
            // SVR4 newc cpio
            if off + 110 > src.len() {
                break;
            }
            let filesize = parse_hex(&src[off + 54..off + 62]);
            let namesize = parse_hex(&src[off + 94..off + 102]);
            let name_start = off + 110;
            let name_end = name_start.saturating_add(namesize).min(src.len());
            let name = String::from_utf8_lossy(&src[name_start..name_end])
                .trim_end_matches('\0')
                .trim_start_matches("./")
                .to_string();
            let after_name = (name_end + 3) & !3;
            let after_data = (after_name.saturating_add(filesize) + 3) & !3;
            off = after_data;
            if name == "TRAILER!!!" {
                break;
            }
            if !name.is_empty() && name != "." {
                names.push(name);
            }
        } else {
            break;
        }
    }
    names
}

fn parse_octal(b: &[u8]) -> usize {
    let s = std::str::from_utf8(b).unwrap_or("").trim();
    usize::from_str_radix(s, 8).unwrap_or(0)
}

fn parse_hex(b: &[u8]) -> usize {
    let s = std::str::from_utf8(b).unwrap_or("").trim();
    usize::from_str_radix(s, 16).unwrap_or(0)
}
