//! Nintendo Switch `.nsp` (PFS0) 与 `.xci` (Gamecard HFS0) 纯 Rust 离线解析器
//! - 无密钥模式：直接读取 PFS0 / HFS0 分区与文件列表、明文 `*.cnmt.xml` 元数据、卡带容量/固件信息、文件名回退解析
//! - 可选密钥模式：自动探测用户本地自备的 `prod.keys`（绝不内置密钥），按 AES-128-XTS/ECB/CTR 解密 Control NCA RomFS 提取官方多语言 NACP 标题与图标

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use roxmltree::Document;

use super::aes128::{aes128_xts_decrypt_sector, Aes128};
use super::game_ps::{
    encode_media_image, finalize_common_game_fields, finalize_size_breakdown,
};
use crate::icon::normalize_icon_to_png;
use crate::model::{format_bytes, GameEntryInfo, GamePackageInfo, KeyValue, PackageInfo};

pub const PFS0_MAGIC: &[u8; 4] = b"PFS0";
pub const HFS0_MAGIC: &[u8; 4] = b"HFS0";
pub const XCI_MAGIC: &[u8; 4] = b"HEAD";

#[derive(Clone, Debug)]
/// Switch 容器（PFS0 / HFS0）内部单文件索引条目
struct FsEntry {
    name: String,
    abs_off: u64,
    size: u64,
    codec: Option<String>,
}

/// 解析 Nintendo Switch `.nsp` (PFS0)
pub fn inspect_switch_nsp(path: &Path, info: &mut PackageInfo) {
    let Ok(mut file) = File::open(path) else {
        info.warnings.push("无法打开 Switch NSP 文件".to_string());
        return;
    };
    let Some(mut entries) = parse_pfs0_entries(&mut file, 0, info.file_size) else {
        info.warnings.push("无效的 Switch NSP (PFS0) 容器头".to_string());
        return;
    };

    let mut game = GamePackageInfo {
        console: "Switch".to_string(),
        container: Some("Nintendo Switch (NSP / PFS0)".to_string()),
        entry_count: Some(entries.len()),
        ..Default::default()
    };

    // 1. 解析明文 *.cnmt.xml（无密钥即可获得 Title ID / Version / Type / NCA 角色映射）
    let mut nca_roles: HashMap<String, String> = HashMap::new();
    let mut cnmt_found = false;
    for e in &entries {
        if e.name.to_ascii_lowercase().ends_with(".cnmt.xml") && e.size > 0 && e.size < 256 * 1024 {
            if let Some(raw) = read_slice(&mut file, e.abs_off, e.size as usize) {
                if let Ok(xml) = std::str::from_utf8(&raw) {
                    apply_cnmt_xml(xml, info, &mut game, &mut nca_roles);
                    cnmt_found = true;
                    break;
                }
            }
        }
    }

    for e in &mut entries {
        let lower = e.name.to_ascii_lowercase();
        if let Some(stem) = lower.strip_suffix(".cnmt.nca") {
            let base = Path::new(stem)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(stem);
            e.codec = Some(
                nca_roles
                    .get(base)
                    .cloned()
                    .unwrap_or_else(|| "Meta NCA".to_string()),
            );
        } else if let Some(stem) = lower.strip_suffix(".nca") {
            let base = Path::new(stem)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(stem);
            e.codec = Some(
                nca_roles
                    .get(base)
                    .cloned()
                    .unwrap_or_else(|| "NCA".to_string()),
            );
        } else if lower.ends_with(".tik") {
            e.codec = Some("Ticket".to_string());
        } else if lower.ends_with(".cert") {
            e.codec = Some("Certificate".to_string());
        } else if lower.ends_with(".xml") {
            e.codec = Some("CNMT XML".to_string());
        } else if lower.ends_with(".jpg") || lower.ends_with(".png") {
            e.codec = Some("Image".to_string());
        }
    }

    // 2. 若用户本机备有 prod.keys：
    //    (a) 若缺失明文 *.cnmt.xml，解密 Meta (*.cnmt.nca) 提取二进制 CNMT 信息与各 NCA 类型映射
    //    (b) 解密 Control NCA 提取官方多语言标题与封面图标
    let keys = load_user_prod_keys(path);
    if let Some(ref ks) = keys {
        let tik_bytes = entries
            .iter()
            .find(|e| e.name.to_ascii_lowercase().ends_with(".tik") && e.size > 0 && e.size <= 8192)
            .and_then(|e| read_slice(&mut file, e.abs_off, e.size as usize));
        if !cnmt_found {
            if let Some(cnmt_bin) =
                try_decrypt_meta_cnmt(&mut file, &entries, tik_bytes.as_deref(), ks)
            {
                if game.title_id.is_none() && !cnmt_bin.title_id.is_empty() {
                    game.title_id = Some(cnmt_bin.title_id.clone());
                }
                if game.category.is_none() && !cnmt_bin.meta_type.is_empty() {
                    game.category = Some(cnmt_bin.meta_type.clone());
                }
                if game.content_version.is_none() && !cnmt_bin.version.is_empty() {
                    let vl = format_switch_version(&cnmt_bin.version);
                    game.content_version = Some(vl.clone());
                    info.version_name = Some(vl);
                }
                if game.required_firmware.is_none() && !cnmt_bin.req_sys_ver.is_empty() {
                    let fw = format_switch_sys_ver(&cnmt_bin.req_sys_ver);
                    game.required_firmware = Some(fw.clone());
                    info.min_os = Some(format!("Horizon OS {fw}"));
                }
                for (nid, role) in &cnmt_bin.nca_roles {
                    nca_roles.insert(nid.clone(), role.clone());
                }
                for e in &mut entries {
                    let lower = e.name.to_ascii_lowercase();
                    if let Some(stem) = lower.strip_suffix(".nca") {
                        let base = Path::new(stem)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or(stem);
                        if let Some(role) = nca_roles.get(base) {
                            e.codec = Some(role.clone());
                        }
                    }
                }
                game.raw_params.push(KeyValue {
                    key: "CNMT.BinarySource".to_string(),
                    value: cnmt_bin.title_id,
                });
            }
        }
        try_decrypt_switch_control(&mut file, &entries, tik_bytes.as_deref(), ks, info, &mut game);
    } else if !cnmt_found {
        info.extra_fields.push(KeyValue {
            key: "Keys".to_string(),
            value: "未检测到用户自备 prod.keys（仅展示未加密容器结构与文件名信息）".to_string(),
        });
    }

    // 3. 文件名回退补齐（Name [0100XXXXXXXXXXXX][v65536].nsp）
    apply_switch_filename_fallback(path, info, &mut game);

    // 4. 若包内直接含明文封面图（如部分整合包）
    if info.icon_png_bytes.is_none() {
        if let Some(img_e) = entries.iter().find(|e| {
            let l = e.name.to_ascii_lowercase();
            (l.ends_with(".jpg") || l.ends_with(".png")) && e.size > 128 && e.size < 4 * 1024 * 1024
        }) {
            if let Some(raw) = read_slice(&mut file, img_e.abs_off, img_e.size as usize) {
                info.icon_png_bytes = Some(raw.clone());
                if let Some(m) = encode_media_image(&img_e.name, &raw, 512) {
                    game.media_images.push(m);
                }
            }
        }
    }

    populate_switch_files_and_breakdown(&entries, info, &mut game);
    finalize_common_game_fields(path, info, game);
}

/// 解析 Nintendo Switch `.xci` (Gamecard Image)
pub fn inspect_switch_xci(path: &Path, info: &mut PackageInfo) {
    let Ok(mut file) = File::open(path) else {
        info.warnings.push("无法打开 Switch XCI 文件".to_string());
        return;
    };
    let mut head = [0u8; 0x200];
    if file.read_exact(&mut head).is_err() || &head[0x100..0x104] != XCI_MAGIC {
        info.warnings.push("无效的 Switch XCI 卡带镜像（0x100 缺少 HEAD 魔数）".to_string());
        return;
    }

    let card_size_code = head[0x10D];
    let card_size_label = match card_size_code {
        0xFA => "1 GB Cart",
        0xF8 => "2 GB Cart",
        0xF0 => "4 GB Cart",
        0xE0 => "8 GB Cart",
        0xE1 => "16 GB Cart",
        0xE2 => "32 GB Cart",
        _ => "Gamecard",
    };

    let mut hfs0_off = u64_le(&head, 0x130);
    if hfs0_off == 0 || hfs0_off + 16 > info.file_size {
        hfs0_off = if info.file_size > 0x10010 { 0x10000 } else { 0 };
    }

    let root_parts = if hfs0_off > 0 {
        parse_hfs0_entries(&mut file, hfs0_off, info.file_size, None)
    } else {
        Vec::new()
    };

    let part_names: Vec<String> = root_parts.iter().map(|p| p.name.clone()).collect();
    let mut all_entries: Vec<FsEntry> = Vec::new();
    for part in &root_parts {
        let sub = parse_hfs0_entries(&mut file, part.abs_off, info.file_size, Some(&part.name));
        if sub.is_empty() {
            all_entries.push(part.clone());
        } else {
            all_entries.extend(sub);
        }
    }

    let mut game = GamePackageInfo {
        console: "Switch".to_string(),
        container: Some(format!("Nintendo Switch (XCI · {card_size_label})")),
        category: Some("Gamecard (XCI)".to_string()),
        distribution: Some("Cartridge Dump".to_string()),
        entry_count: Some(all_entries.len()),
        ..Default::default()
    };

    if !part_names.is_empty() {
        game.raw_params.push(KeyValue {
            key: "Partitions".to_string(),
            value: part_names.join(", "),
        });
    }
    game.raw_params.push(KeyValue {
        key: "CartridgeCapacity".to_string(),
        value: card_size_label.to_string(),
    });
    game.raw_params.push(KeyValue {
        key: "RootHfs0Offset".to_string(),
        value: format!("{hfs0_off:#x}"),
    });

    if let Some(ks) = load_user_prod_keys(path) {
        if let Some(cnmt_bin) = try_decrypt_meta_cnmt(&mut file, &all_entries, None, &ks) {
            if game.title_id.is_none() && !cnmt_bin.title_id.is_empty() {
                game.title_id = Some(cnmt_bin.title_id);
            }
            if game.content_version.is_none() && !cnmt_bin.version.is_empty() {
                let vl = format_switch_version(&cnmt_bin.version);
                game.content_version = Some(vl.clone());
                info.version_name = Some(vl);
            }
            if game.required_firmware.is_none() && !cnmt_bin.req_sys_ver.is_empty() {
                let fw = format_switch_sys_ver(&cnmt_bin.req_sys_ver);
                game.required_firmware = Some(fw.clone());
                info.min_os = Some(format!("Horizon OS {fw}"));
            }
            for e in &mut all_entries {
                let lower = e.name.to_ascii_lowercase();
                if let Some(stem) = lower.strip_suffix(".nca") {
                    let base = Path::new(stem)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(stem);
                    if let Some(role) = cnmt_bin.nca_roles.get(base) {
                        e.codec = Some(role.clone());
                    }
                }
            }
        }
        try_decrypt_switch_control(&mut file, &all_entries, None, &ks, info, &mut game);
    }

    apply_switch_filename_fallback(path, info, &mut game);
    populate_switch_files_and_breakdown(&all_entries, info, &mut game);
    finalize_common_game_fields(path, info, game);
}

/// 极速提取 Switch 图标（仅当本地存在 prod.keys 或容器内有明文图片时返回）
pub fn extract_switch_icon_from_reader<R: Read + Seek>(
    mut reader: R,
    file_name: &str,
    max_size: u32,
) -> Option<Vec<u8>> {
    let target_px = if max_size > 0 { max_size } else { 256 };
    let file_len = reader.seek(SeekFrom::End(0)).ok()?;
    reader.seek(SeekFrom::Start(0)).ok()?;
    let mut head = [0u8; 0x200];
    let n = reader.read(&mut head).ok()?;
    let entries = if n >= 16 && &head[0..4] == PFS0_MAGIC {
        parse_pfs0_entries(&mut reader, 0, file_len)?
    } else if n >= 0x200 && &head[0x100..0x104] == XCI_MAGIC {
        let mut hfs0_off = u64_le(&head, 0x130);
        if hfs0_off == 0 || hfs0_off + 16 > file_len {
            hfs0_off = 0x10000;
        }
        let roots = parse_hfs0_entries(&mut reader, hfs0_off, file_len, None);
        let mut out = Vec::new();
        for r in &roots {
            out.extend(parse_hfs0_entries(&mut reader, r.abs_off, file_len, Some(&r.name)));
        }
        out
    } else {
        return None;
    };

    if let Some(ks) = load_user_prod_keys(Path::new(file_name)) {
        let tik = entries
            .iter()
            .find(|e| e.name.to_ascii_lowercase().ends_with(".tik") && e.size <= 8192)
            .and_then(|e| read_slice(&mut reader, e.abs_off, e.size as usize));
        if let Some((_, _, Some(icon_raw))) =
            decrypt_control_nca_meta(&mut reader, &entries, tik.as_deref(), &ks)
        {
            return normalize_icon_to_png(&icon_raw, target_px);
        }
    }

    if let Some(img_e) = entries.iter().find(|e| {
        let l = e.name.to_ascii_lowercase();
        (l.ends_with(".jpg") || l.ends_with(".png")) && e.size > 128 && e.size < 4 * 1024 * 1024
    }) {
        let raw = read_slice(&mut reader, img_e.abs_off, img_e.size as usize)?;
        return normalize_icon_to_png(&raw, target_px);
    }
    None
}

/// 解析 Switch PFS0（.nsp）分区文件表
fn parse_pfs0_entries<R: Read + Seek>(r: &mut R, base_off: u64, total_size: u64) -> Option<Vec<FsEntry>> {
    r.seek(SeekFrom::Start(base_off)).ok()?;
    let mut hdr = [0u8; 16];
    r.read_exact(&mut hdr).ok()?;
    if &hdr[0..4] != PFS0_MAGIC {
        return None;
    }
    let num = u32_le(&hdr, 4) as usize;
    let str_size = u32_le(&hdr, 8) as usize;
    if num == 0 || num > 20_000 || str_size > 16 * 1024 * 1024 {
        return None;
    }
    let mut raw_tab = vec![0u8; num * 24];
    r.read_exact(&mut raw_tab).ok()?;
    let mut strtab = vec![0u8; str_size];
    r.read_exact(&mut strtab).ok()?;
    let data_base = base_off + 16 + (num as u64) * 24 + (str_size as u64);

    let mut out = Vec::with_capacity(num);
    for i in 0..num {
        let b = &raw_tab[i * 24..(i + 1) * 24];
        let off = u64_le(b, 0);
        let size = u64_le(b, 8);
        let name_off = u32_le(b, 16) as usize;
        let name = if name_off < strtab.len() {
            let end = strtab[name_off..]
                .iter()
                .position(|&c| c == 0)
                .map(|p| name_off + p)
                .unwrap_or(strtab.len());
            String::from_utf8_lossy(&strtab[name_off..end]).into_owned()
        } else {
            format!("file_{i}")
        };
        let abs_off = data_base.saturating_add(off);
        if abs_off <= total_size {
            out.push(FsEntry {
                name,
                abs_off,
                size,
                codec: None,
            });
        }
    }
    Some(out)
}

/// 解析 Switch HFS0（.xci）分区文件表
fn parse_hfs0_entries<R: Read + Seek>(
    r: &mut R,
    base_off: u64,
    total_size: u64,
    prefix: Option<&str>,
) -> Vec<FsEntry> {
    if r.seek(SeekFrom::Start(base_off)).is_err() {
        return Vec::new();
    }
    let mut hdr = [0u8; 16];
    if r.read_exact(&mut hdr).is_err() || &hdr[0..4] != HFS0_MAGIC {
        return Vec::new();
    }
    let num = u32_le(&hdr, 4) as usize;
    let str_size = u32_le(&hdr, 8) as usize;
    if num == 0 || num > 20_000 || str_size > 16 * 1024 * 1024 {
        return Vec::new();
    }
    let mut raw_tab = vec![0u8; num * 64];
    if r.read_exact(&mut raw_tab).is_err() {
        return Vec::new();
    }
    let mut strtab = vec![0u8; str_size];
    if r.read_exact(&mut strtab).is_err() {
        return Vec::new();
    }
    let data_base = base_off + 16 + (num as u64) * 64 + (str_size as u64);

    let mut out = Vec::with_capacity(num);
    for i in 0..num {
        let b = &raw_tab[i * 64..(i + 1) * 64];
        let off = u64_le(b, 0);
        let size = u64_le(b, 8);
        let name_off = u32_le(b, 16) as usize;
        let raw_name = if name_off < strtab.len() {
            let end = strtab[name_off..]
                .iter()
                .position(|&c| c == 0)
                .map(|p| name_off + p)
                .unwrap_or(strtab.len());
            String::from_utf8_lossy(&strtab[name_off..end]).into_owned()
        } else {
            format!("file_{i}")
        };
        let full_name = match prefix {
            Some(p) if !p.is_empty() => format!("{p}/{raw_name}"),
            _ => raw_name,
        };
        let abs_off = data_base.saturating_add(off);
        if abs_off <= total_size {
            let codec = if full_name.to_ascii_lowercase().ends_with(".nca") {
                Some("NCA".to_string())
            } else {
                None
            };
            out.push(FsEntry {
                name: full_name,
                abs_off,
                size,
                codec,
            });
        }
    }
    out
}

/// 解析 *.cnmt.xml 并映射 Title ID、版本、系统要求与 NCA 角色
fn apply_cnmt_xml(
    xml: &str,
    info: &mut PackageInfo,
    game: &mut GamePackageInfo,
    nca_roles: &mut HashMap<String, String>,
) {
    let Ok(doc) = Document::parse(xml) else {
        return;
    };
    for node in doc.descendants().filter(|n| n.is_element()) {
        let tag = node.tag_name().name();
        let text = node.text().map(str::trim).unwrap_or("");
        match tag {
            "Type" if game.category.is_none() && !text.is_empty() => {
                game.category = Some(text.to_string());
                game.raw_params.push(KeyValue {
                    key: "CNMT.Type".to_string(),
                    value: text.to_string(),
                });
            }
            "Id" if game.title_id.is_none() && !text.is_empty() => {
                let clean = text.trim_start_matches("0x").trim_start_matches("0X").to_ascii_uppercase();
                game.title_id = Some(clean.clone());
                game.raw_params.push(KeyValue {
                    key: "CNMT.TitleId".to_string(),
                    value: clean,
                });
            }
            "Version" if game.content_version.is_none() && !text.is_empty() => {
                let ver_label = format_switch_version(text);
                game.content_version = Some(ver_label.clone());
                info.version_name = Some(ver_label);
                game.raw_params.push(KeyValue {
                    key: "CNMT.Version".to_string(),
                    value: text.to_string(),
                });
            }
            "RequiredSystemVersion" if !text.is_empty() => {
                let fw = format_switch_sys_ver(text);
                game.required_firmware = Some(fw.clone());
                info.min_os = Some(format!("Horizon OS {fw}"));
                game.raw_params.push(KeyValue {
                    key: "RequiredSystemVersion".to_string(),
                    value: format!("{fw} ({text})"),
                });
            }
            "Content" => {
                let ctype = node
                    .children()
                    .find(|c| c.has_tag_name("Type"))
                    .and_then(|c| c.text())
                    .map(str::trim)
                    .unwrap_or("");
                let cid = node
                    .children()
                    .find(|c| c.has_tag_name("Id"))
                    .and_then(|c| c.text())
                    .map(|s| s.trim().to_ascii_lowercase())
                    .unwrap_or_default();
                if !cid.is_empty() && !ctype.is_empty() {
                    nca_roles.insert(cid, ctype.to_string());
                }
            }
            _ => {}
        }
    }
}

/// 将 Switch 十进制版本号格式化为含补丁号的可读文本
fn format_switch_version(raw: &str) -> String {
    if let Ok(v) = raw.parse::<u32>() {
        if v == 0 {
            "1.0.0 (v0)".to_string()
        } else if v % 65536 == 0 {
            format!("v{v} (Patch #{})", v / 65536)
        } else {
            format!("v{v}")
        }
    } else {
        raw.to_string()
    }
}

/// 将 Switch 32 位系统版本编码转换为 Horizon OS 版本号
fn format_switch_sys_ver(raw: &str) -> String {
    if let Ok(n) = raw.parse::<u32>() {
        if n > 0 {
            let major = (n >> 26) & 0x3F;
            let minor = (n >> 20) & 0x3F;
            let micro = (n >> 16) & 0x0F;
            return format!("{major}.{minor}.{micro}");
        }
    }
    raw.to_string()
}

/// 当容器内未提取到明文元数据时从文件名兜底识别游戏标题、Title ID 与版本
fn apply_switch_filename_fallback(path: &Path, info: &mut PackageInfo, game: &mut GamePackageInfo) {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    // 解析方括号标签 [0100XXXXXXXXXXXX] 和 [v65536]
    let mut rest = stem;
    let mut clean_parts: Vec<&str> = Vec::new();
    while let Some(lb) = rest.find('[') {
        let before = rest[..lb].trim();
        if !before.is_empty() {
            clean_parts.push(before);
        }
        if let Some(rb) = rest[lb + 1..].find(']') {
            let tag = rest[lb + 1..lb + 1 + rb].trim();
            if tag.len() == 16 && tag.chars().all(|c| c.is_ascii_hexdigit()) && game.title_id.is_none() {
                game.title_id = Some(tag.to_ascii_uppercase());
            } else if (tag.starts_with('v') || tag.starts_with('V'))
                && tag[1..].chars().all(|c| c.is_ascii_digit())
                && game.content_version.is_none()
            {
                let v = format_switch_version(&tag[1..]);
                game.content_version = Some(v.clone());
                info.version_name = Some(v);
            }
            rest = &rest[lb + 1 + rb + 1..];
        } else {
            break;
        }
    }
    if !rest.trim().is_empty() {
        clean_parts.push(rest.trim());
    }
    if info.app_name.is_none() {
        let joined = clean_parts.join(" ").trim_matches(|c| c == '-' || c == '_' || c == ' ').to_string();
        if !joined.is_empty() {
            info.app_name = Some(joined);
        }
    }
    // 根据 Title ID 尾数推断类型（000=Base, 800=Update, 其他=DLC）
    if game.category.is_none() {
        if let Some(tid) = game.title_id.as_deref() {
            if tid.len() == 16 {
                let tail = &tid[13..16];
                let cat = if tail == "000" {
                    "Base Game"
                } else if tail == "800" {
                    "Update (Patch)"
                } else {
                    "DLC / Add-On"
                };
                game.category = Some(cat.to_string());
            }
        }
    }
}

/// 汇总 Switch 容器文件列表并统计各类型 NCA 体积构成
fn populate_switch_files_and_breakdown(
    entries: &[FsEntry],
    info: &mut PackageInfo,
    game: &mut GamePackageInfo,
) {
    let mut acc: BTreeMap<&'static str, (&'static str, u64)> = BTreeMap::new();
    let mut total = 0u64;
    for e in entries {
        game.files.push(GameEntryInfo {
            path: e.name.clone(),
            size: e.size,
            size_human: format_bytes(e.size),
            codec: e.codec.clone(),
        });
        if e.size > 0 {
            let lower = e.name.to_ascii_lowercase();
            let (k, l) = if lower.ends_with(".cnmt.nca") || lower.ends_with(".xml") {
                ("other", "Meta / CNMT")
            } else if lower.ends_with(".nca") {
                if e.codec.as_deref() == Some("Control") {
                    ("resources", "Control / Icons")
                } else {
                    ("binary", "Game Data (NCA)")
                }
            } else if lower.ends_with(".tik") || lower.ends_with(".cert") {
                ("native", "Tickets / Certs")
            } else {
                ("assets", "Other Files")
            };
            let slot = acc.entry(k).or_insert((l, 0));
            slot.1 = slot.1.saturating_add(e.size);
            total = total.saturating_add(e.size);
        }
    }
    if total > 0 {
        info.size_breakdown = finalize_size_breakdown(acc, total);
    }
}

// ---------- 可选用户自备 prod.keys 的 Control NCA / NACP 解密 ----------

/// 用户自备 Switch prod.keys 解析结果（绝不内置任何密钥）
struct SwitchKeys {
    header_key: [u8; 32],
    kaek_app: HashMap<u8, [u8; 16]>,
    titlekek: HashMap<u8, [u8; 16]>,
}

/// 按标准搜索路径加载用户自备 prod.keys 文件
fn load_user_prod_keys(target_path: &Path) -> Option<SwitchKeys> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(env_p) = std::env::var("APPLOOK_PROD_KEYS") {
        candidates.push(PathBuf::from(env_p));
    }
    if let Some(parent) = target_path.parent() {
        candidates.push(parent.join("prod.keys"));
    }
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(home);
        candidates.push(h.join(".config").join("applook").join("prod.keys"));
        candidates.push(h.join(".switch").join("prod.keys"));
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let a = PathBuf::from(appdata);
        candidates.push(a.join("AppLook").join("prod.keys"));
    }

    let content = candidates
        .into_iter()
        .find_map(|p| fs::read_to_string(p).ok())?;

    let mut header_key: Option<[u8; 32]> = None;
    let mut kaek_app: HashMap<u8, [u8; 16]> = HashMap::new();
    let mut titlekek: HashMap<u8, [u8; 16]> = HashMap::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim();
        if k == "header_key" {
            if let Some(bytes) = decode_hex_exact::<32>(v) {
                header_key = Some(bytes);
            }
        } else if let Some(idx_s) = k.strip_prefix("key_area_key_application_") {
            if let (Ok(idx), Some(bytes)) = (u8::from_str_radix(idx_s, 16), decode_hex_exact::<16>(v)) {
                kaek_app.insert(idx, bytes);
            }
        } else if let Some(idx_s) = k.strip_prefix("titlekek_") {
            if let (Ok(idx), Some(bytes)) = (u8::from_str_radix(idx_s, 16), decode_hex_exact::<16>(v)) {
                titlekek.insert(idx, bytes);
            }
        }
    }

    Some(SwitchKeys {
        header_key: header_key?,
        kaek_app,
        titlekek,
    })
}

fn try_decrypt_switch_control<R: Read + Seek>(
    reader: &mut R,
    entries: &[FsEntry],
    tik_bytes: Option<&[u8]>,
    keys: &SwitchKeys,
    info: &mut PackageInfo,
    game: &mut GamePackageInfo,
) {
    if let Some((title, publisher, icon_opt)) = decrypt_control_nca_meta(reader, entries, tik_bytes, keys) {
        if let Some(t) = title.filter(|s| !s.is_empty()) {
            info.app_name = Some(t);
        }
        if let Some(pub_s) = publisher.filter(|s| !s.is_empty()) {
            info.publisher = Some(pub_s);
        }
        if let Some(raw_icon) = icon_opt {
            info.icon_png_bytes = Some(raw_icon.clone());
            if let Some(media) = encode_media_image("control/icon.jpg", &raw_icon, 512) {
                game.media_images.push(media);
            }
        }
        info.push_tech_tag("prod.keys Decrypted");
    }
}

/// 二进制 .cnmt 解析结果（Title ID、版本、类型、最低系统版本与 NCA 角色表）
pub(crate) struct BinaryCnmtInfo {
    title_id: String,
    version: String,
    meta_type: String,
    req_sys_ver: String,
    nca_roles: HashMap<String, String>,
}

/// 解密 Meta NCA (`*.cnmt.nca`, content_type == 1) 的 PFS0 节并解析二进制 `.cnmt` 结构
fn try_decrypt_meta_cnmt<R: Read + Seek>(
    reader: &mut R,
    entries: &[FsEntry],
    tik_bytes: Option<&[u8]>,
    keys: &SwitchKeys,
) -> Option<BinaryCnmtInfo> {
    let mut metas: Vec<&FsEntry> = entries
        .iter()
        .filter(|e| {
            let l = e.name.to_ascii_lowercase();
            (l.ends_with(".cnmt.nca") || (l.ends_with(".nca") && e.size <= 512 * 1024))
                && e.size >= 0xC00
        })
        .collect();
    metas.sort_by_key(|e| if e.name.to_ascii_lowercase().ends_with(".cnmt.nca") { 0u8 } else { 1 });

    for e in metas.into_iter().take(6) {
        let Some(enc_hdr) = read_slice(reader, e.abs_off, 0xC00) else {
            continue;
        };
        let mut dec_hdr = Vec::with_capacity(0xC00);
        for s in 0u128..6 {
            let tweak = s.to_be_bytes();
            let sec = aes128_xts_decrypt_sector(
                &keys.header_key,
                &tweak,
                &enc_hdr[(s as usize) * 0x200..((s as usize) + 1) * 0x200],
            );
            dec_hdr.extend_from_slice(&sec);
        }
        if (&dec_hdr[0x200..0x204] != b"NCA3" && &dec_hdr[0x200..0x204] != b"NCA2")
            || dec_hdr[0x205] != 1
        {
            continue;
        }
        let sec_key = resolve_nca_section_key(&dec_hdr, tik_bytes, keys)?;

        for sec_idx in 0..4usize {
            let start = u32_le(&dec_hdr, 0x240 + sec_idx * 16) as u64;
            let end = u32_le(&dec_hdr, 0x244 + sec_idx * 16) as u64;
            if start == 0 || end <= start {
                continue;
            }
            let fsh = &dec_hdr[0x400 + sec_idx * 0x200..0x400 + (sec_idx + 1) * 0x200];
            if fsh[3] != 2 || (fsh[4] != 1 && fsh[4] != 3) {
                continue;
            }
            let secoff_rel = start * 0x200;
            let sec_len = ((end - start) * 0x200).min(2 * 1024 * 1024) as usize;
            let Some(raw_sec) = read_slice(reader, e.abs_off.saturating_add(secoff_rel), sec_len) else {
                continue;
            };
            let plain_sec = if fsh[4] == 3 {
                let mut sctr = [0u8; 8];
                sctr.copy_from_slice(&fsh[0x140..0x148]);
                sctr.reverse();
                let mut iv = [0u8; 16];
                iv[0..8].copy_from_slice(&sctr);
                Aes128::new(&sec_key).apply_ctr(&iv, secoff_rel, &raw_sec)
            } else {
                raw_sec
            };

            let pfs_off = u64_le(fsh, 0x40) as usize;
            if pfs_off + 16 > plain_sec.len() || &plain_sec[pfs_off..pfs_off + 4] != PFS0_MAGIC {
                continue;
            }
            let num = u32_le(&plain_sec, pfs_off + 4) as usize;
            let sts = u32_le(&plain_sec, pfs_off + 8) as usize;
            if num == 0 || num > 64 || pfs_off + 16 + num * 24 + sts > plain_sec.len() {
                continue;
            }
            let tab = &plain_sec[pfs_off + 16..pfs_off + 16 + num * 24];
            let stb = &plain_sec[pfs_off + 16 + num * 24..pfs_off + 16 + num * 24 + sts];
            let data_base = pfs_off + 16 + num * 24 + sts;

            for j in 0..num {
                let fo = u64_le(tab, j * 24) as usize;
                let fz = u64_le(tab, j * 24 + 8) as usize;
                let so = u32_le(tab, j * 24 + 16) as usize;
                if so >= stb.len() {
                    continue;
                }
                let se = stb[so..].iter().position(|&c| c == 0).map(|p| so + p).unwrap_or(stb.len());
                let nm = String::from_utf8_lossy(&stb[so..se]);
                if !nm.to_ascii_lowercase().ends_with(".cnmt") || fz < 0x20 || data_base + fo + fz > plain_sec.len() {
                    continue;
                }
                return parse_binary_cnmt(&plain_sec[data_base + fo..data_base + fo + fz]);
            }
        }
    }
    None
}

/// 解析二进制 `.cnmt` 字节切片（纯函数，便于单元测试覆盖）
pub(crate) fn parse_binary_cnmt(data: &[u8]) -> Option<BinaryCnmtInfo> {
    if data.len() < 0x20 {
        return None;
    }
    let tid = u64_le(data, 0);
    if tid == 0 {
        return None;
    }
    let ver = u32_le(data, 8);
    let ctype = data[0x0C];
    let toff = u16::from_le_bytes([data[0x0E], data[0x0F]]) as usize;
    let ccnt = (u16::from_le_bytes([data[0x10], data[0x11]]) as usize).min(128);
    let sysver = u32_le(data, 0x18);

    let meta_type = match ctype {
        0x01 => "System",
        0x02 => "SystemData",
        0x03 => "SystemUpdate",
        0x80 => "Application",
        0x81 => "Patch",
        0x82 => "AddOnContent",
        _ => "ContentMeta",
    }
    .to_string();

    let mut nca_roles = HashMap::new();
    for k in 0..ccnt {
        let bo = 0x20 + toff + k * 0x38;
        if bo + 0x38 > data.len() {
            break;
        }
        let nid: String = data[bo + 0x20..bo + 0x30]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let role = match data[bo + 0x36] {
            0 => "Meta",
            1 => "Program",
            2 => "Data",
            3 => "Control",
            4 => "HtmlDocument",
            5 => "LegalInformation",
            6 => "DeltaFragment",
            _ => "NCA",
        };
        nca_roles.insert(nid, role.to_string());
    }

    Some(BinaryCnmtInfo {
        title_id: format!("{tid:016X}"),
        version: ver.to_string(),
        meta_type,
        req_sys_ver: if sysver > 0 { sysver.to_string() } else { String::new() },
        nca_roles,
    })
}

/// 解密后的 Control NCA 元信息（游戏标题、发布者、封面 JPEG 字节）
type ControlNcaMeta = (Option<String>, Option<String>, Option<Vec<u8>>);

/// 根据 NCA 头与可选 Ticket 推导分节 AES-128 密钥
fn resolve_nca_section_key(
    dec_hdr: &[u8],
    tik_bytes: Option<&[u8]>,
    keys: &SwitchKeys,
) -> Option<[u8; 16]> {
    let crypto = dec_hdr[0x206].max(dec_hdr[0x220]).saturating_sub(1);
    let rights = &dec_hdr[0x230..0x240];
    if rights.iter().any(|&b| b != 0) {
        let tik = tik_bytes?;
        if tik.len() < 0x1CF {
            return None;
        }
        let tk = keys.titlekek.get(&crypto)?;
        let dec = Aes128::new(tk).decrypt_ecb(&tik[0x1BF..0x1CF]);
        dec.try_into().ok()
    } else {
        let kak = keys.kaek_app.get(&crypto)?;
        let dec_area = Aes128::new(kak).decrypt_ecb(&dec_hdr[0x300..0x340]);
        dec_area[32..48].try_into().ok()
    }
}

/// 扫描并解密 Control NCA 的 RomFS 分区，提取 NACP 标题、发行商与 JPEG 封面
fn decrypt_control_nca_meta<R: Read + Seek>(
    reader: &mut R,
    entries: &[FsEntry],
    tik_bytes: Option<&[u8]>,
    keys: &SwitchKeys,
) -> Option<ControlNcaMeta> {
    // 筛选体积适中的 NCA 候选（Control NCA 通常在 200KB ~ 20MB 之间）
    let mut ncas: Vec<&FsEntry> = entries
        .iter()
        .filter(|e| {
            let l = e.name.to_ascii_lowercase();
            l.ends_with(".nca") && !l.ends_with(".cnmt.nca") && e.size >= 0xC00 && e.size <= 64 * 1024 * 1024
        })
        .collect();
    // 优先检查标记为 Control 的条目，其次按体积从小到大查
    ncas.sort_by_key(|e| (if e.codec.as_deref() == Some("Control") { 0u8 } else { 1 }, e.size));

    for e in ncas.into_iter().take(8) {
        let Some(enc_hdr) = read_slice(reader, e.abs_off, 0xC00) else {
            continue;
        };
        let mut dec_hdr = Vec::with_capacity(0xC00);
        for s in 0u128..6 {
            let tweak = s.to_be_bytes();
            let sec = aes128_xts_decrypt_sector(
                &keys.header_key,
                &tweak,
                &enc_hdr[(s as usize) * 0x200..((s as usize) + 1) * 0x200],
            );
            dec_hdr.extend_from_slice(&sec);
        }
        if &dec_hdr[0x200..0x204] != b"NCA3" && &dec_hdr[0x200..0x204] != b"NCA2" {
            continue;
        }
        // content_type == 2 表示 Control NCA
        if dec_hdr[0x205] != 2 {
            continue;
        }

        // 复用统一分节密钥推导逻辑（自动区分 TitleKey 与 KeyArea 加密）
        let Some(sec_key) = resolve_nca_section_key(&dec_hdr, tik_bytes, keys) else {
            continue;
        };

        // 第 0 节为 RomFS
        let media_start = u32_le(&dec_hdr, 0x240) as u64 * 0x200;
        let media_end = u32_le(&dec_hdr, 0x244) as u64 * 0x200;
        if media_end <= media_start || media_end - media_start > 32 * 1024 * 1024 {
            continue;
        }
        let sec_hdr = &dec_hdr[0x400..0x600];
        let mut sctr = [0u8; 8];
        sctr.copy_from_slice(&sec_hdr[0x140..0x148]);
        sctr.reverse();
        let mut iv = [0u8; 16];
        iv[0..8].copy_from_slice(&sctr);

        let Some(enc_sec) = read_slice(
            reader,
            e.abs_off.saturating_add(media_start),
            (media_end - media_start) as usize,
        ) else {
            continue;
        };
        let dec_sec = Aes128::new(&sec_key).apply_ctr(&iv, media_start, &enc_sec);

        // 在解密后的 RomFS 字节中定位 NACP（含连续标题区）和 JPEG 图标（FFD8FFE0..FFD9）
        let icon = extract_first_jpeg(&dec_sec);
        let (title, publisher) = extract_nacp_title_and_pub(&dec_sec);
        if title.is_some() || icon.is_some() {
            return Some((title, publisher, icon));
        }
    }
    None
}

/// 从解密后的 RomFS 字节中定位并提取首张内嵌 JPEG 封面图
fn extract_first_jpeg(data: &[u8]) -> Option<Vec<u8>> {
    let start = data.windows(3).position(|w| w == [0xFF, 0xD8, 0xFF])?;
    let end_rel = data[start + 2..].windows(2).position(|w| w == [0xFF, 0xD9])?;
    let end = start + 2 + end_rel + 2;
    if end - start >= 1024 && end - start <= 2 * 1024 * 1024 {
        Some(data[start..end].to_vec())
    } else {
        None
    }
}

/// 从解密后的 RomFS 中启发式解析 control.nacp 多语言标题与发行商
fn extract_nacp_title_and_pub(romfs: &[u8]) -> (Option<String>, Option<String>) {
    // RomFS 内 control.nacp 为 0x4000 字节结构：前 16 组 0x300 字节为各语言 (Title[0x200], Publisher[0x100])
    // 通常位于 RomFS 数据区头部（在 IVFC 魔数之后按 0x1000 对齐）
    for base in (0..romfs.len().saturating_sub(0x3100)).step_by(0x200) {
        // 启发式匹配：0x3000 处通常存在 ASCII 版本字符串或 ISBN/0x3060 版本
        let ver_slice = &romfs[base + 0x3060..base + 0x3070];
        let ver_end = ver_slice.iter().position(|&b| b == 0).unwrap_or(16);
        let ver_ok = ver_end > 0
            && ver_end <= 15
            && ver_slice[..ver_end]
                .iter()
                .all(|&b| b.is_ascii_digit() || b == b'.' || b == b'v');
        if !ver_ok {
            continue;
        }
        // 读取美英(0)/简中(15)/繁中(14)/日文(2)等第一个非空标题
        for lang_idx in [15usize, 14, 0, 1, 2, 3, 4] {
            let off = base + lang_idx * 0x300;
            if off + 0x300 > romfs.len() {
                continue;
            }
            let t = read_utf8_cstr(&romfs[off..off + 0x200]);
            let p = read_utf8_cstr(&romfs[off + 0x200..off + 0x300]);
            if !t.is_empty() && t.chars().count() <= 120 && !t.contains('\u{FFFD}') {
                return (
                    Some(t),
                    if !p.is_empty() && !p.contains('\u{FFFD}') {
                        Some(p)
                    } else {
                        None
                    },
                );
            }
        }
    }
    (None, None)
}

fn read_utf8_cstr(slice: &[u8]) -> String {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    String::from_utf8(slice[..end].to_vec())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn decode_hex_exact<const N: usize>(hex: &str) -> Option<[u8; N]> {
    if hex.len() != N * 2 {
        return None;
    }
    let mut out = [0u8; N];
    for i in 0..N {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn read_slice<R: Read + Seek>(r: &mut R, off: u64, len: usize) -> Option<Vec<u8>> {
    if len == 0 || len > 64 * 1024 * 1024 {
        return None;
    }
    r.seek(SeekFrom::Start(off)).ok()?;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf).ok()?;
    Some(buf)
}

fn u32_le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn u64_le(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_binary_cnmt_application_and_entries() {
        // 构造标准 Switch 二进制 .cnmt（0x20 头部 + 0x10 扩展头 + 2 条 0x38 内容记录）
        let mut raw = vec![0u8; 0x20 + 0x10 + 2 * 0x38];
        // Title ID: 0100F2C0115B6000
        raw[0..8].copy_from_slice(&0x0100_F2C0_115B_6000u64.to_le_bytes());
        // Version: 65536
        raw[8..12].copy_from_slice(&65536u32.to_le_bytes());
        // ContentMetaType: 0x80 (Application)
        raw[0x0C] = 0x80;
        // ExtendedHeaderSize (table offset): 0x10
        raw[0x0E..0x10].copy_from_slice(&0x0010u16.to_le_bytes());
        // ContentCount: 2
        raw[0x10..0x12].copy_from_slice(&2u16.to_le_bytes());
        // RequiredSystemVersion
        raw[0x18..0x1C].copy_from_slice(&1074266112u32.to_le_bytes());

        // Entry 0: Program NCA (type=1)
        let e0 = 0x30;
        let id0 = [0xAAu8; 16];
        raw[e0 + 0x20..e0 + 0x30].copy_from_slice(&id0);
        raw[e0 + 0x36] = 1;

        // Entry 1: Control NCA (type=3)
        let e1 = 0x30 + 0x38;
        let id1 = [0xBBu8; 16];
        raw[e1 + 0x20..e1 + 0x30].copy_from_slice(&id1);
        raw[e1 + 0x36] = 3;

        let parsed = parse_binary_cnmt(&raw).expect("应成功解析二进制 CNMT");
        assert_eq!(parsed.title_id, "0100F2C0115B6000");
        assert_eq!(parsed.version, "65536");
        assert_eq!(parsed.meta_type, "Application");
        assert_eq!(parsed.req_sys_ver, "1074266112");
        assert_eq!(parsed.nca_roles.get(&"aa".repeat(16)).map(String::as_str), Some("Program"));
        assert_eq!(parsed.nca_roles.get(&"bb".repeat(16)).map(String::as_str), Some("Control"));
    }
}
