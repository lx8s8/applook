//! Xbox 360 游戏包纯 Rust 离线解析器：
//! - STFS 容器（`CON ` / `LIVE` / `PIRS`：GOD 头、XBLA、DLC、Title Update），提取 Title ID、Media ID、UTF-16BE 标题与内嵌 PNG 缩略图 (`@0x171A`)
//! - XEX2 可执行文件（`.xex`，魔数 `XEX2`），解析 Execution Info (`0x00040006`) 中的 Title ID、Media ID、版本号与多碟信息

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use super::game_ps::{encode_media_image, finalize_common_game_fields};
use crate::icon::normalize_icon_to_png;
use crate::model::{format_bytes, GameEntryInfo, GamePackageInfo, KeyValue, PackageInfo};

pub const XEX2_MAGIC: &[u8; 4] = b"XEX2";
pub const STFS_MAGICS: [&[u8; 4]; 3] = [b"CON ", b"LIVE", b"PIRS"];

/// 判断文件头是否命中 Xbox 360 STFS 或 XEX2
pub fn is_xbox360_magic(head: &[u8]) -> bool {
    if head.len() < 4 {
        return false;
    }
    let m = &head[0..4];
    m == XEX2_MAGIC || STFS_MAGICS.iter().any(|&s| s == m)
}

/// 供游戏光盘 XDVDFS ISO 与目录解析器复用：从任意 `Read + Seek` 片段提取 XEX2 Execution Info
pub(crate) struct XexExecMeta {
    pub media_id: String,
    pub title_id: String,
    pub version: String,
    pub base_version: String,
    pub disc_num: u8,
    pub disc_count: u8,
}

/// 读取指定偏移处的 Xbox 360 XEX2 执行元信息（供独立 .xex 与 XDVDFS ISO 复用）
pub(crate) fn read_xex2_exec_meta<R: Read + Seek>(reader: &mut R, base_off: u64) -> Option<XexExecMeta> {
    reader.seek(SeekFrom::Start(base_off)).ok()?;
    let mut head = [0u8; 0x20];
    reader.read_exact(&mut head).ok()?;
    if &head[0..4] != XEX2_MAGIC {
        return None;
    }
    let header_count = (u32_be(&head, 0x14) as usize).min(256);
    if header_count == 0 {
        return None;
    }
    let mut tab = vec![0u8; header_count * 8];
    reader.seek(SeekFrom::Start(base_off + 0x18)).ok()?;
    reader.read_exact(&mut tab).ok()?;

    for i in 0..header_count {
        let hid = u32_be(&tab, i * 8);
        let hoff = u32_be(&tab, i * 8 + 4) as u64;
        if hid == 0x0004_0006 {
            let mut ex = [0u8; 24];
            reader.seek(SeekFrom::Start(base_off.saturating_add(hoff))).ok()?;
            if reader.read(&mut ex).unwrap_or(0) >= 20 {
                let media_id = format!("{:08X}", u32_be(&ex, 0));
                let ver_raw = u32_be(&ex, 4);
                let base_raw = u32_be(&ex, 8);
                let title_id = format!("{:08X}", u32_be(&ex, 12));
                return Some(XexExecMeta {
                    media_id,
                    title_id,
                    version: if ver_raw > 0 { format_xex_version(ver_raw) } else { String::new() },
                    base_version: if base_raw > 0 { format_xex_version(base_raw) } else { String::new() },
                    disc_num: ex[18],
                    disc_count: ex[19],
                });
            }
        }
    }
    None
}

/// 解析 Xbox 360 STFS 包或 XEX2 可执行文件
pub fn inspect_xbox360_file(path: &Path, info: &mut PackageInfo) {
    let Ok(mut file) = File::open(path) else {
        info.warnings.push("无法打开 Xbox 360 文件".to_string());
        return;
    };
    let mut magic = [0u8; 4];
    if file.read_exact(&mut magic).is_err() {
        info.warnings.push("读取 Xbox 360 文件头失败".to_string());
        return;
    }
    let _ = file.seek(SeekFrom::Start(0));

    if &magic == XEX2_MAGIC {
        inspect_xex2(&mut file, path, info);
    } else if STFS_MAGICS.contains(&&magic) {
        inspect_stfs(&mut file, path, info);
    } else {
        info.warnings.push("无法识别的 Xbox 360 文件格式".to_string());
    }
}

/// 极速提取 Xbox 360 STFS 内嵌 PNG 缩略图
pub fn extract_xbox360_icon_from_reader<R: Read + Seek>(
    mut reader: R,
    max_size: u32,
) -> Option<Vec<u8>> {
    let mut raw = vec![0u8; 0x20000];
    let n = reader.read(&mut raw).ok()?;
    raw.truncate(n);
    if raw.len() < 0x1800 || !STFS_MAGICS.iter().any(|&s| s == &raw[0..4]) {
        return None;
    }
    let png = extract_stfs_png(&raw)?;
    let target_px = if max_size > 0 { max_size } else { 256 };
    normalize_icon_to_png(&png, target_px)
}

/// 解析 Xbox 360 STFS 容器（CON / LIVE / PIRS）元数据与内嵌封面图
fn inspect_stfs<R: Read + Seek>(reader: &mut R, path: &Path, info: &mut PackageInfo) {
    let mut raw = vec![0u8; 0x20000];
    let n = reader.read(&mut raw).unwrap_or(0);
    raw.truncate(n);
    if raw.len() < 0x1800 {
        info.warnings.push("Xbox 360 文件头不完整".to_string());
        return;
    }

    let magic_str = String::from_utf8_lossy(&raw[0..4]).trim().to_string();
    let content_type = u32_be(&raw, 0x344);
    let media_id = format!("{:08X}", u32_be(&raw, 0x354));
    let title_id = format!("{:08X}", u32_be(&raw, 0x360));
    let title_name = decode_utf16_be(&raw[0x411..0x411 + 256]);
    let display_name = decode_utf16_be(&raw[0x1691..0x1691 + 128]);

    let ctype_label = match content_type {
        0x0000_0001 => "Saved Game",
        0x0000_0002 => "Marketplace / DLC",
        0x0000_7000 => "Games on Demand (GOD)",
        0x000D_0000 => "Xbox Live Arcade (XBLA)",
        0x000B_0000 => "Title Update (TU)",
        0x0008_0000 => "Game Demo",
        other => {
            info.extra_fields.push(KeyValue {
                key: "Content Type Hex".to_string(),
                value: format!("{other:#010x}"),
            });
            "STFS Package"
        }
    };

    let mut game = GamePackageInfo {
        console: "Xbox 360".to_string(),
        container: Some(format!("Xbox 360 STFS ({magic_str})")),
        title_id: Some(title_id.clone()),
        media_id: Some(media_id.clone()),
        category: Some(ctype_label.to_string()),
        distribution: Some(if magic_str == "LIVE" || magic_str == "PIRS" {
            "Signed (LIVE/PIRS)".to_string()
        } else {
            "Console Signed (CON)".to_string()
        }),
        is_official: Some(magic_str == "LIVE" || magic_str == "PIRS"),
        ..Default::default()
    };

    if !title_name.is_empty() {
        info.app_name = Some(title_name.clone());
    } else if !display_name.is_empty() {
        info.app_name = Some(display_name.clone());
    }
    if !display_name.is_empty() && Some(display_name.as_str()) != info.app_name.as_deref() {
        info.description = Some(display_name.clone());
    }

    if let Some(png) = extract_stfs_png(&raw) {
        info.icon_png_bytes = Some(png.clone());
        game.files.push(GameEntryInfo {
            path: "thumbnail.png".to_string(),
            size: png.len() as u64,
            size_human: format_bytes(png.len() as u64),
            codec: Some("PNG".to_string()),
            ..Default::default()
        });
        if let Some(m) = encode_media_image("thumbnail.png", &png, 512) {
            game.media_images.push(m);
        }
    }

    game.raw_params.push(KeyValue { key: "Magic".to_string(), value: magic_str });
    game.raw_params.push(KeyValue { key: "TitleID".to_string(), value: title_id });
    game.raw_params.push(KeyValue { key: "MediaID".to_string(), value: media_id });
    game.raw_params.push(KeyValue { key: "ContentType".to_string(), value: format!("{content_type:#010x} ({ctype_label})") });
    if !title_name.is_empty() {
        game.raw_params.push(KeyValue { key: "TitleName".to_string(), value: title_name });
    }
    game.entry_count = Some(game.files.len());

    finalize_common_game_fields(path, info, game);
}

/// 解析 Xbox 360 XEX2 可执行文件头与执行信息
fn inspect_xex2<R: Read + Seek>(reader: &mut R, path: &Path, info: &mut PackageInfo) {
    let mut head = [0u8; 0x20];
    if reader.read_exact(&mut head).is_err() {
        info.warnings.push("XEX2 文件头读取失败".to_string());
        return;
    }
    let header_count = (u32_be(&head, 0x14) as usize).min(256);
    let mut tab = vec![0u8; header_count * 8];
    if reader.seek(SeekFrom::Start(0x18)).is_err() || reader.read_exact(&mut tab).is_err() {
        info.warnings.push("读取 XEX2 文件信息失败".to_string());
        return;
    }

    let mut media_id = String::new();
    let mut title_id = String::new();
    let mut version_raw = 0u32;
    let mut base_version = 0u32;
    let mut disc_num = 0u8;
    let mut disc_count = 0u8;

    for i in 0..header_count {
        let hid = u32_be(&tab, i * 8);
        let hoff = u32_be(&tab, i * 8 + 4) as u64;
        if hid == 0x0004_0006 {
            let mut ex = [0u8; 24];
            if reader.seek(SeekFrom::Start(hoff)).is_ok() && reader.read(&mut ex).unwrap_or(0) >= 20 {
                media_id = format!("{:08X}", u32_be(&ex, 0));
                version_raw = u32_be(&ex, 4);
                base_version = u32_be(&ex, 8);
                title_id = format!("{:08X}", u32_be(&ex, 12));
                disc_num = ex[18];
                disc_count = ex[19];
            }
            break;
        }
    }

    let ver_str = if version_raw > 0 {
        format_xex_version(version_raw)
    } else {
        String::new()
    };

    let mut game = GamePackageInfo {
        console: "Xbox 360".to_string(),
        container: Some("Xbox 360 Executable (XEX2)".to_string()),
        title_id: if title_id.is_empty() { None } else { Some(title_id.clone()) },
        media_id: if media_id.is_empty() { None } else { Some(media_id.clone()) },
        category: Some("Executable (XEX2)".to_string()),
        content_version: if ver_str.is_empty() { None } else { Some(ver_str.clone()) },
        master_version: if base_version > 0 {
            Some(format_xex_version(base_version))
        } else {
            None
        },
        ..Default::default()
    };

    if disc_count > 1 && disc_num > 0 {
        info.extra_fields.push(KeyValue {
            key: "Disc".to_string(),
            value: format!("Disc {disc_num} / {disc_count}"),
        });
    }

    game.raw_params.push(KeyValue { key: "TitleID".to_string(), value: title_id });
    game.raw_params.push(KeyValue { key: "MediaID".to_string(), value: media_id });
    if !ver_str.is_empty() {
        game.raw_params.push(KeyValue { key: "Version".to_string(), value: ver_str });
    }

    finalize_common_game_fields(path, info, game);
}

/// 将 32 位压缩版本号解码为点分四段格式
fn format_xex_version(v: u32) -> String {
    let major = (v >> 28) & 0x0F;
    let minor = (v >> 24) & 0x0F;
    let build = (v >> 8) & 0xFFFF;
    let qfe = v & 0xFF;
    format!("{major}.{minor}.{build}.{qfe}")
}

/// 从 STFS 头 0x171A 偏移处提取完整 PNG 缩略图（定位 IEND 块结束）
fn extract_stfs_png(raw: &[u8]) -> Option<Vec<u8>> {
    const OFF: usize = 0x171A;
    if raw.len() < OFF + 8 || &raw[OFF..OFF + 8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let mut pos = OFF + 8;
    while pos + 12 <= raw.len() {
        let len = u32_be(raw, pos) as usize;
        if len > 4 * 1024 * 1024 {
            return None;
        }
        let ctype = &raw[pos + 4..pos + 8];
        pos = pos.saturating_add(12 + len);
        if pos > raw.len() {
            return None;
        }
        if ctype == b"IEND" {
            return Some(raw[OFF..pos].to_vec());
        }
    }
    None
}

/// 将大端 UTF-16 字节序列解码为去除空字符的 UTF-8 字符串
fn decode_utf16_be(bytes: &[u8]) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.chunks_exact(2) {
        let u = u16::from_be_bytes([chunk[0], chunk[1]]);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    String::from_utf16_lossy(&units).trim().to_string()
}

/// 按大端序读取 32 位无符号整数
fn u32_be(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
