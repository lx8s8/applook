//! Debian / iOS Jailbreak Tweak (`.deb`) 纯 Rust 解析器
//! - 解析标准 Unix `ar` 归档（`!<arch>\n`）
//! - 支持 `control.tar*` 与 `data.tar*` 的无压缩 / gzip / xz / zstd 解压
//! - 提取 Debian `control` 元数据（Package / Name / Version / Architecture / Author / Depends / Description）
//! - 识别 iOS 越狱 Tweak（MobileSubstrate / Substitute / ElleKit，含 Rootless `/var/jb`），
//!   解析嵌入 `.dylib` 的 Mach-O 架构与 `.plist` 注入目标过滤器（Bundles / Executables）

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufReader, Cursor, Read};
use std::path::Path;

use flate2::read::GzDecoder;

use super::apple_macho::inspect_macho;
use crate::model::{format_bytes, KeyValue, NativeLibInfo, PackageInfo, SizeSegment};

const MAX_DEB_MEMBER_BYTES: usize = 64 << 20;
const MAX_TAR_DECOMPRESSED_BYTES: usize = 128 << 20;

/// 解析 `.deb` 归档文件
pub fn inspect_deb_file(path: &Path, info: &mut PackageInfo) {
    let Ok(file) = File::open(path) else {
        info.warnings.push("无法打开 DEB 文件".to_string());
        return;
    };
    let mut reader = BufReader::new(file);
    let mut magic = [0u8; 8];
    if reader.read_exact(&mut magic).is_err() || &magic != b"!<arch>\n" {
        info.warnings
            .push("无效的 DEB 归档头（缺少 !<arch> 魔数）".to_string());
        return;
    }

    let mut control_raw: Option<(String, Vec<u8>)> = None;
    let mut data_raw: Option<(String, Vec<u8>)> = None;

    // 逐个读取 ar 成员（60 字节 ASCII 头 + 2 字节对齐数据体）
    loop {
        let mut hdr = [0u8; 60];
        if reader.read_exact(&mut hdr).is_err() {
            break;
        }
        if &hdr[58..60] != b"`\n" {
            break;
        }
        let raw_name = std::str::from_utf8(&hdr[0..16]).unwrap_or("").trim();
        let name = raw_name.trim_end_matches('/').to_string();
        let size_str = std::str::from_utf8(&hdr[48..58]).unwrap_or("").trim();
        let Ok(size) = size_str.parse::<usize>() else {
            break;
        };

        let want = name.starts_with("control.tar") || name.starts_with("data.tar");
        if want && size <= MAX_DEB_MEMBER_BYTES {
            let mut body = vec![0u8; size];
            if reader.read_exact(&mut body).is_err() {
                break;
            }
            if name.starts_with("control.tar") {
                control_raw = Some((name, body));
            } else if name.starts_with("data.tar") {
                data_raw = Some((name, body));
            }
        } else {
            // 跳过 debian-binary 或超大成员
            if std::io::copy(&mut reader.by_ref().take(size as u64), &mut std::io::sink()).is_err()
            {
                break;
            }
        }

        // ar 成员按偶数字节对齐
        if size % 2 == 1 {
            let mut pad = [0u8; 1];
            let _ = reader.read_exact(&mut pad);
        }
    }

    // 1. 解析 control.tar*
    if let Some((cname, cbytes)) = control_raw {
        if let Some(tar_bytes) = decompress_tar(&cname, &cbytes) {
            let entries = parse_tar_entries(&tar_bytes);
            let mut maintainer_scripts = Vec::new();
            for entry in &entries {
                let base = entry.name.trim_start_matches("./");
                if base == "control" {
                    parse_debian_control(&entry.data, info);
                } else if matches!(
                    base,
                    "preinst" | "postinst" | "prerm" | "postrm" | "extrainst_"
                ) {
                    maintainer_scripts.push(base.to_string());
                }
            }
            if !maintainer_scripts.is_empty() {
                info.extra_fields.push(KeyValue {
                    key: "Maintainer Scripts".to_string(),
                    value: maintainer_scripts.join(", "),
                });
                info.warnings.push(format!(
                    "包含维护者安装脚本 ({})，安装时将以 root 权限执行",
                    maintainer_scripts.join(", ")
                ));
            }
        }
    } else {
        info.warnings
            .push("DEB 归档内未找到 control.tar".to_string());
    }

    // 2. 解析 data.tar*（识别 iOS Tweak、动态库、体积构成）
    if let Some((dname, dbytes)) = data_raw {
        if let Some(tar_bytes) = decompress_tar(&dname, &dbytes) {
            let entries = parse_tar_entries(&tar_bytes);
            analyze_deb_payload(&entries, info);
        }
    }

    // 平台归类修正：若为 Debian Linux 架构则平台标记为 Linux
    let is_ios = info.architectures.iter().any(|a| a.starts_with("iphoneos"))
        || info.tech_tags.iter().any(|t| t.contains("Tweak") || t.contains("Rootless"));
    if !is_ios {
        info.platform = "Linux".to_string();
    }
}

/// 解压 .tar / .tar.gz / .tar.xz / .tar.zst（纯 Rust 实现）
fn decompress_tar(name: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    let lower = name.to_ascii_lowercase();
    let mut out = Vec::new();
    if lower.ends_with(".gz") {
        let dec = GzDecoder::new(Cursor::new(bytes));
        dec.take(MAX_TAR_DECOMPRESSED_BYTES as u64)
            .read_to_end(&mut out)
            .ok()?;
        Some(out)
    } else if lower.ends_with(".xz") {
        let mut cursor = Cursor::new(bytes);
        lzma_rs::xz_decompress(&mut cursor, &mut out).ok()?;
        Some(out)
    } else if lower.ends_with(".lzma") {
        let mut cursor = Cursor::new(bytes);
        lzma_rs::lzma_decompress(&mut cursor, &mut out).ok()?;
        Some(out)
    } else if lower.ends_with(".zst") {
        let dec = ruzstd::StreamingDecoder::new(Cursor::new(bytes)).ok()?;
        dec.take(MAX_TAR_DECOMPRESSED_BYTES as u64)
            .read_to_end(&mut out)
            .ok()?;
        Some(out)
    } else if lower.ends_with(".tar") {
        Some(bytes.to_vec())
    } else {
        None
    }
}

struct TarEntry<'a> {
    name: String,
    size: u64,
    is_dir: bool,
    data: &'a [u8],
}

/// 轻量纯 Rust USTAR/PAX tar 解析器
fn parse_tar_entries<'a>(buf: &'a [u8]) -> Vec<TarEntry<'a>> {
    let mut out = Vec::new();
    let mut off = 0usize;
    let mut next_long_name: Option<String> = None;

    while off + 512 <= buf.len() {
        let hdr = &buf[off..off + 512];
        // 连续全 0 块表示 tar 结束
        if hdr.iter().all(|&b| b == 0) {
            break;
        }
        let typeflag = hdr[156];
        let name_part = read_cstr(&hdr[0..100]);
        let prefix_part = read_cstr(&hdr[345..500]);
        let size = parse_tar_size(&hdr[124..136]);

        let data_start = off + 512;
        let data_end = data_start.saturating_add(size as usize).min(buf.len());
        let data = &buf[data_start..data_end];
        let blocks = ((size as usize) + 511) / 512;
        off = data_start.saturating_add(blocks * 512);

        // GNU LongLink ('L') 覆盖下一个条目的路径
        if typeflag == b'L' {
            next_long_name = Some(
                String::from_utf8_lossy(data)
                    .trim_end_matches('\0')
                    .to_string(),
            );
            continue;
        }
        // 跳过 PAX 扩展头（'x' / 'g'）
        if typeflag == b'x' || typeflag == b'g' {
            continue;
        }

        let full_name = if let Some(ln) = next_long_name.take() {
            ln
        } else if !prefix_part.is_empty() {
            format!("{prefix_part}/{name_part}")
        } else {
            name_part
        };

        let is_dir = typeflag == b'5' || full_name.ends_with('/');
        out.push(TarEntry {
            name: full_name,
            size,
            is_dir,
            data,
        });
    }
    out
}

fn read_cstr(slice: &[u8]) -> String {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).to_string()
}

fn parse_tar_size(slice: &[u8]) -> u64 {
    // 兼容 GNU base-256 编码与标准八进制 ASCII
    if slice.first().copied() == Some(0x80) {
        let mut val = 0u64;
        for &b in &slice[1..] {
            val = (val << 8) | (b as u64);
        }
        return val;
    }
    let s = read_cstr(slice);
    u64::from_str_radix(s.trim(), 8).unwrap_or(0)
}

fn parse_debian_control(bytes: &[u8], info: &mut PackageInfo) {
    let text = String::from_utf8_lossy(bytes);
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let mut current_key: Option<String> = None;

    for line in text.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(ref k) = current_key {
                if let Some(val) = fields.get_mut(k) {
                    let trimmed = line.trim();
                    if trimmed == "." {
                        val.push('\n');
                    } else {
                        if !val.is_empty() {
                            val.push(' ');
                        }
                        val.push_str(trimmed);
                    }
                }
            }
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            current_key = Some(key.clone());
            fields.insert(key, val);
        }
    }

    info.package_id = fields.get("package").cloned();
    info.app_name = fields
        .get("name")
        .cloned()
        .or_else(|| info.package_id.clone());
    info.version_name = fields.get("version").cloned();
    info.publisher = fields
        .get("author")
        .or_else(|| fields.get("maintainer"))
        .cloned();
    info.description = fields.get("description").cloned();

    if let Some(arch) = fields.get("architecture") {
        if !arch.is_empty() {
            info.architectures.push(arch.clone());
            if arch == "iphoneos-arm64" {
                info.push_tech_tag("Rootless iOS");
            } else if arch == "iphoneos-arm" {
                info.push_tech_tag("Rootful iOS");
            }
        }
    }

    for (key, label) in [
        ("section", "Section"),
        ("depends", "Depends"),
        ("conflicts", "Conflicts"),
        ("homepage", "Homepage"),
        ("depiction", "Depiction"),
        ("installed-size", "Installed Size (KB)"),
    ] {
        if let Some(v) = fields.get(key) {
            if !v.is_empty() {
                info.extra_fields.push(KeyValue {
                    key: label.to_string(),
                    value: v.clone(),
                });
            }
        }
    }
}

fn analyze_deb_payload(entries: &[TarEntry<'_>], info: &mut PackageInfo) {
    let mut is_tweak = false;
    let mut is_rootless = false;
    let mut injected_targets = BTreeSet::new();
    let mut file_count = 0usize;

    let mut acc: BTreeMap<&'static str, (&'static str, u64)> = BTreeMap::new();
    let mut total_bytes = 0u64;

    for e in entries {
        if e.is_dir {
            continue;
        }
        file_count += 1;
        let clean = e.name.trim_start_matches("./").trim_start_matches('/');
        let lower = clean.to_ascii_lowercase();

        if lower.starts_with("var/jb/") {
            is_rootless = true;
        }
        if lower.contains("mobilesubstrate/dynamiclibraries/") {
            is_tweak = true;
        }

        // 分类体积构成
        let (seg_key, seg_label) = if lower.ends_with(".dylib") || lower.ends_with(".so") || lower.contains(".framework/") {
            ("native", "Libraries / Dylibs")
        } else if lower.starts_with("usr/bin/") || lower.starts_with("bin/") || lower.starts_with("sbin/") || lower.starts_with("var/jb/usr/bin/") {
            ("binary", "Executables")
        } else if lower.contains(".bundle/") || lower.ends_with(".png") || lower.ends_with(".car") || lower.ends_with(".plist") {
            ("resources", "Resources / Bundles")
        } else {
            ("other", "Other")
        };
        let slot = acc.entry(seg_key).or_insert((seg_label, 0));
        slot.1 = slot.1.saturating_add(e.size);
        total_bytes = total_bytes.saturating_add(e.size);

        // 解析嵌入的 .dylib
        if lower.ends_with(".dylib") {
            let fname = clean.rsplit('/').next().unwrap_or(clean);
            let mut fmt_info = None;
            let mut abi = "Mach-O".to_string();
            if let Some(m) = inspect_macho(fname, e.data) {
                if !m.architectures.is_empty() {
                    abi = m.architectures.join(" / ");
                }
                let mut parts = Vec::new();
                if m.pie == Some(true) {
                    parts.push("PIE");
                }
                if m.uses_swift {
                    parts.push("Swift");
                }
                if m.uses_objc {
                    parts.push("ObjC");
                }
                if !parts.is_empty() {
                    fmt_info = Some(parts.join(" · "));
                }
                if info.macho.is_none() {
                    info.macho = Some(m);
                }
            }
            info.native_libs.push(NativeLibInfo {
                name: fname.to_string(),
                abi,
                size: e.size,
                size_human: format_bytes(e.size),
                format_info: fmt_info,
                page_16kb_aligned: None,
                alignment_note: Some(clean.to_string()),
                rule_label: None,
                rule_category: None,
                rule_id: None,
            });
        }

        // 解析 MobileSubstrate Filter plist（列出注入的 Bundle ID / 进程名）
        if lower.contains("mobilesubstrate/dynamiclibraries/") && lower.ends_with(".plist") {
            if let Ok(plist::Value::Dictionary(dict)) = plist::from_bytes(e.data) {
                if let Some(plist::Value::Dictionary(filter)) = dict.get("Filter") {
                    for key in ["Bundles", "Executables", "Classes"] {
                        if let Some(plist::Value::Array(arr)) = filter.get(key) {
                            for item in arr {
                                if let Some(s) = item.as_string() {
                                    injected_targets.insert(s.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if is_tweak {
        info.push_tech_tag("iOS Tweak");
    }
    if is_rootless {
        info.push_tech_tag("Rootless (/var/jb)");
    }
    if !injected_targets.is_empty() {
        info.extra_fields.push(KeyValue {
            key: "Hook Targets".to_string(),
            value: injected_targets.into_iter().collect::<Vec<_>>().join(", "),
        });
    }
    if file_count > 0 {
        info.extra_fields.push(KeyValue {
            key: "Payload Files".to_string(),
            value: format!("{file_count}"),
        });
    }

    if total_bytes > 0 {
        let mut segs: Vec<SizeSegment> = acc
            .into_iter()
            .filter(|(_, (_, b))| *b > 0)
            .map(|(k, (l, b))| SizeSegment {
                key: k.to_string(),
                label: l.to_string(),
                bytes: b,
                bytes_human: format_bytes(b),
                percent: (b as f64 * 100.0 / total_bytes as f64) as f32,
            })
            .collect();
        segs.sort_by(|a, b| b.bytes.cmp(&a.bytes));
        info.size_breakdown = segs;
    }
}
