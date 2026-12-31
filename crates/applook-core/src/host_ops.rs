//! 跨平台桌面宿主通用高级操作引擎
//! - 统一处理游戏包单文件原始字节提取（支持 PS4/PS5 PKG、Switch NSP/XCI 与解包游戏目录）
//! - 统一生成 WebView 文件内联预览载荷（图片 Data URL / JSON 美化 / UTF-8 文本 / 16 字节对齐 Hex Dump）
//! - 统一批量导出游戏媒体图集（兼容 Switch 离线缓存图集与主机包内嵌高清图）

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use base64::Engine;
use serde::Serialize;

use crate::formats::detect_kind;
use crate::i18n::Lang;
use crate::model::{format_bytes, PackageKind};

/// 单文件提取字节上限（64 MB）
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
/// 文本内联预览上限（512 KB）
const MAX_TEXT_PREVIEW_BYTES: usize = 512 * 1024;
/// 文本预览展示字符上限（64 KB）
const MAX_TEXT_DISPLAY_CHARS: usize = 65_536;

/// 前端 `window.__applookShowEntryPreview` 标准 JSON 载荷
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEntryPreviewPayload {
    pub path: String,
    pub meta: String,
    pub kind: &'static str,
    pub content: String,
    pub data_url: String,
}

/// 统一按条目路径提取游戏包内单文件原始字节（支持 PS4/PS5 PKG、Switch NSP/XCI 与解包目录）
pub fn extract_game_entry_bytes(path: &Path, entry_path: &str) -> Option<Vec<u8>> {
    let trimmed = entry_path.trim();
    if trimmed.is_empty() {
        return None;
    }

    if path.is_dir() {
        return extract_dir_entry_bytes(path, trimmed);
    }

    match detect_kind(path) {
        Some(PackageKind::SwitchNsp | PackageKind::SwitchXci) => {
            crate::formats::game_switch::extract_switch_entry_bytes(path, trimmed)
        }
        Some(PackageKind::Ps4Pkg | PackageKind::Ps5Pkg) => {
            crate::formats::game_ps::extract_ps_pkg_entry_bytes(path, trimmed)
        }
        _ => crate::formats::game_ps::extract_ps_pkg_entry_bytes(path, trimmed),
    }
}

/// 安全从解包游戏目录中读取相对路径文件（严格阻断 `..` 路径穿越与绝对路径逃逸）
fn extract_dir_entry_bytes(root: &Path, rel_entry: &str) -> Option<Vec<u8>> {
    let clean_rel = rel_entry.replace('\\', "/");
    let rel = Path::new(clean_rel.trim_start_matches('/'));
    let mut safe_rel = PathBuf::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(seg) => safe_rel.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if safe_rel.as_os_str().is_empty() {
        return None;
    }

    let target = root.join(safe_rel);
    let canon_root = fs::canonicalize(root).ok()?;
    let canon_target = fs::canonicalize(&target).ok()?;
    if !canon_target.starts_with(&canon_root) || !canon_target.is_file() {
        return None;
    }
    let meta = fs::metadata(&canon_target).ok()?;
    if meta.len() == 0 || meta.len() > MAX_ENTRY_BYTES {
        return None;
    }
    let f = File::open(&canon_target).ok()?;
    let mut buf = Vec::with_capacity(meta.len() as usize);
    f.take(MAX_ENTRY_BYTES + 1).read_to_end(&mut buf).ok()?;
    if (buf.len() as u64) > MAX_ENTRY_BYTES {
        return None;
    }
    Some(buf)
}

/// 提取游戏包单个条目并格式化为前端内联预览载荷（图片 / JSON 美化 / 文本 / Hex Dump）
pub fn preview_game_entry(path: &Path, entry_path: &str, lang: Lang) -> GameEntryPreviewPayload {
    let raw = extract_game_entry_bytes(path, entry_path);
    let meta = raw
        .as_ref()
        .map(|b| format_bytes(b.len() as u64))
        .unwrap_or_default();

    let Some(bytes) = raw.filter(|b| !b.is_empty()) else {
        return GameEntryPreviewPayload {
            path: entry_path.to_string(),
            meta,
            kind: "text",
            content: lang.shell_strings().preview_entry_unavailable.to_string(),
            data_url: String::new(),
        };
    };

    // 1. 识别主流栅格图片（PNG / JPEG / WebP）
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        return GameEntryPreviewPayload {
            path: entry_path.to_string(),
            meta,
            kind: "image",
            content: String::new(),
            data_url: format!("data:image/png;base64,{b64}"),
        };
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        return GameEntryPreviewPayload {
            path: entry_path.to_string(),
            meta,
            kind: "image",
            content: String::new(),
            data_url: format!("data:image/jpeg;base64,{b64}"),
        };
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        return GameEntryPreviewPayload {
            path: entry_path.to_string(),
            meta,
            kind: "image",
            content: String::new(),
            data_url: format!("data:image/webp;base64,{b64}"),
        };
    }

    // 2. 识别常见可读文本文件（JSON 自动美化排版）
    let lower = entry_path.to_ascii_lowercase();
    let is_text_ext = lower.ends_with(".json")
        || lower.ends_with(".xml")
        || lower.ends_with(".txt")
        || lower.ends_with(".ini")
        || lower.ends_with(".cfg")
        || lower.ends_with(".csv")
        || lower.ends_with(".yaml")
        || lower.ends_with(".yml")
        || lower.ends_with(".plist")
        || lower.ends_with(".md")
        || lower.ends_with(".log");

    if is_text_ext && bytes.len() <= MAX_TEXT_PREVIEW_BYTES {
        let trimmed = strip_trailing_nuls(&bytes);
        if let Ok(text) = std::str::from_utf8(trimmed) {
            let formatted = if lower.ends_with(".json") {
                serde_json::from_str::<serde_json::Value>(text)
                    .ok()
                    .and_then(|v| serde_json::to_string_pretty(&v).ok())
                    .unwrap_or_else(|| text.to_string())
            } else {
                text.to_string()
            };
            let content = truncate_utf8_chars(&formatted, MAX_TEXT_DISPLAY_CHARS);
            return GameEntryPreviewPayload {
                path: entry_path.to_string(),
                meta,
                kind: "text",
                content,
                data_url: String::new(),
            };
        }
    }

    // 3. 兜底输出 16 字节对齐 Hex + ASCII Dump（前 512 字节）
    GameEntryPreviewPayload {
        path: entry_path.to_string(),
        meta,
        kind: "text",
        content: build_hex_dump(&bytes, 512),
        data_url: String::new(),
    }
}

/// 批量导出应用包/游戏包内的全部媒体图集至目标目录，返回导出文件数
pub fn export_game_images(path: &Path, out_dir: &Path) -> Result<usize, String> {
    let info = crate::inspect_path(path)?;
    let Some(game) = info.game else {
        return Ok(0);
    };
    if game.media_images.is_empty() {
        return Ok(0);
    }

    fs::create_dir_all(out_dir).map_err(|e| format!("创建图集输出目录失败: {e}"))?;
    let mut used_names: HashSet<String> = HashSet::new();
    let mut count = 0usize;

    for (idx, img) in game.media_images.iter().enumerate() {
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(&img.png_base64) else {
            continue;
        };
        if bytes.is_empty() {
            continue;
        }
        let default_ext = if bytes.starts_with(b"\x89PNG") {
            "png"
        } else {
            "jpg"
        };
        let raw_base = Path::new(&img.name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let mut safe = sanitize_export_filename(raw_base);
        if safe.is_empty() {
            safe = format!("image_{idx}.{default_ext}");
        }
        // 根据实际载荷魔数校正后缀，防止 JPEG 载荷写入 .png 造成部分查看器报错
        let is_jpeg = bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF;
        if is_jpeg && safe.to_ascii_lowercase().ends_with(".png") {
            safe.truncate(safe.len() - 4);
            safe.push_str(".jpg");
        } else if bytes.starts_with(b"\x89PNG") && safe.to_ascii_lowercase().ends_with(".jpg") {
            safe.truncate(safe.len() - 4);
            safe.push_str(".png");
        }

        // 重名自动追加序号后缀
        let mut final_name = safe.clone();
        let mut dup = 1usize;
        while !used_names.insert(final_name.to_ascii_lowercase()) {
            let p = Path::new(&safe);
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("image");
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or(default_ext);
            final_name = format!("{stem}_{dup}.{ext}");
            dup += 1;
        }

        if fs::write(out_dir.join(&final_name), &bytes).is_ok() {
            count += 1;
        }
    }

    Ok(count)
}

fn strip_trailing_nuls(bytes: &[u8]) -> &[u8] {
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == 0 {
        end -= 1;
    }
    &bytes[..end]
}

fn truncate_utf8_chars(s: &str, max_chars: usize) -> String {
    let mut iter = s.char_indices();
    if let Some((byte_idx, _)) = iter.nth(max_chars) {
        format!("{}\n… (truncated)", &s[..byte_idx])
    } else {
        s.to_string()
    }
}

fn build_hex_dump(bytes: &[u8], max_bytes: usize) -> String {
    let take = bytes.len().min(max_bytes);
    let mut out = String::with_capacity(take * 4 + 64);
    for (row_idx, chunk) in bytes[..take].chunks(16).enumerate() {
        let off = row_idx * 16;
        out.push_str(&format!("{off:08X}  "));
        for i in 0..16 {
            if i < chunk.len() {
                out.push_str(&format!("{:02X} ", chunk[i]));
            } else {
                out.push_str("   ");
            }
            if i == 7 {
                out.push(' ');
            }
        }
        out.push(' ');
        for &b in chunk {
            let ch = if (0x20..=0x7E).contains(&b) {
                b as char
            } else {
                '.'
            };
            out.push(ch);
        }
        out.push('\n');
    }
    if bytes.len() > take {
        out.push_str(&format!(
            "… ({} total, showing first {take} bytes)",
            format_bytes(bytes.len() as u64)
        ));
    }
    out
}

fn sanitize_export_filename(raw: &str) -> String {
    raw.chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'))
        .collect::<String>()
        .trim_matches('.')
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preview_game_entry_switch_xml_and_dir_traversal_block() {
        let dir = std::env::temp_dir().join(format!("applook_host_ops_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        // 构造带明文 meta.cnmt.xml 的最小 NSP
        let xml = b"<ContentMeta><Type>Application</Type><Id>0x0100123456789000</Id></ContentMeta>";
        let fname = b"meta.cnmt.xml\0";
        let mut pfs0 = Vec::new();
        pfs0.extend_from_slice(b"PFS0");
        pfs0.extend_from_slice(&1u32.to_le_bytes());
        pfs0.extend_from_slice(&(fname.len() as u32).to_le_bytes());
        pfs0.extend_from_slice(&0u32.to_le_bytes());
        pfs0.extend_from_slice(&0u64.to_le_bytes());
        pfs0.extend_from_slice(&(xml.len() as u64).to_le_bytes());
        pfs0.extend_from_slice(&0u32.to_le_bytes());
        pfs0.extend_from_slice(&0u32.to_le_bytes());
        pfs0.extend_from_slice(fname);
        pfs0.extend_from_slice(xml);
        let nsp = dir.join("demo.nsp");
        fs::write(&nsp, &pfs0).unwrap();

        let prev = preview_game_entry(&nsp, "meta.cnmt.xml", Lang::ZhHans);
        assert_eq!(prev.kind, "text");
        assert!(prev.content.contains("0x0100123456789000"));

        // 验证目录读取及路径穿越防护
        let sub = dir.join("game_dir");
        fs::create_dir_all(sub.join("sce_sys")).unwrap();
        fs::write(sub.join("sce_sys/param.json"), br#"{"titleId":"PPSA01234"}"#).unwrap();
        let prev_json = preview_game_entry(&sub, "sce_sys/param.json", Lang::En);
        assert_eq!(prev_json.kind, "text");
        assert!(prev_json.content.contains("\n"));
        assert!(prev_json.content.contains("PPSA01234"));
        assert!(extract_game_entry_bytes(&sub, "../demo.nsp").is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
