//! Linux freedesktop 缩略图生成器（兼容 Nautilus / Dolphin / Thunar / Nemo / Caja / RustyFiles）

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

/// 解析 freedesktop 传入的 `file://` URI 或本地路径，支持 `%XX` UTF-8 百分号解码
pub fn decode_input_uri(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("file://") {
        let stripped = if let Some(after_local) = rest.strip_prefix("localhost/") {
            format!("/{after_local}")
        } else {
            rest.to_string()
        };
        let decoded = percent_decode_to_string(&stripped);
        PathBuf::from(decoded)
    } else {
        PathBuf::from(trimmed)
    }
}

/// 将百分号编码的 URI 路径解码为 UTF-8 字符串
pub fn percent_decode_to_string(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

/// 解析单个十六进制字符为 0..=15 数值
fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// 为指定包生成带圆角与右下角格式角标的 PNG 缩略图并原子写入目标路径
/// 对非受支持文件（例如普通操作系统 ISO）返回 Err 以便文件管理器回退默认图标
pub fn generate_thumbnail(input_raw: &str, output: &Path, size: u32) -> Result<(), String> {
    let path = decode_input_uri(input_raw);
    if !path.exists() {
        return Err(format!("输入路径不存在: {}", path.display()));
    }
    if !applook_core::is_supported_path(&path) {
        return Err(format!("非受支持的应用包或主机游戏格式: {}", path.display()));
    }

    let side = if size == 0 { 256 } else { size.clamp(32, 512) };
    let mut icon_png = applook_core::extract_icon_png(&path, side).ok().flatten();
    if icon_png.is_none() {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if (ext == "nsp" || ext == "xci")
            && applook_core::switch_cache::ensure_switch_icon_cached_for_path(&path).is_some()
        {
            icon_png = applook_core::extract_icon_png(&path, side).ok().flatten();
        }
    }
    let (badge_text, badge_rgb) = applook_core::thumb::badge_for_path(&path);
    let png_bytes =
        applook_core::thumb::compose_thumbnail_png(icon_png.as_deref(), badge_text, badge_rgb, side)?;

    atomic_write(output, &png_bytes)
}

/// 通过同目录临时文件 + rename 原子落盘，避免文件管理器读到未写完的 PNG
fn atomic_write(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("创建输出目录失败: {e}"))?;

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_name = format!(".applook-thumb-{}-{nanos}.tmp", process::id());
    let tmp_path = parent.join(tmp_name);

    let write_res = (|| -> std::io::Result<()> {
        let mut f = File::create(&tmp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("写入临时缩略图失败: {e}"));
    }

    if let Err(e) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("原子替换目标缩略图失败: {e}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_input_uri_utf8_and_spaces() {
        let p = decode_input_uri("file:///home/user/My%20Games/%E6%B5%8B%E8%AF%95%20PS5.pkg");
        assert_eq!(p, PathBuf::from("/home/user/My Games/测试 PS5.pkg"));

        let p2 = decode_input_uri("file://localhost/tmp/demo%2B1.apk");
        assert_eq!(p2, PathBuf::from("/tmp/demo+1.apk"));

        let p3 = decode_input_uri("/var/tmp/plain.ipa");
        assert_eq!(p3, PathBuf::from("/var/tmp/plain.ipa"));
    }

    #[test]
    fn test_reject_non_game_iso() {
        let dir = std::env::temp_dir().join(format!("applook_linux_thumb_test_{}", process::id()));
        let _ = fs::create_dir_all(&dir);
        let iso = dir.join("ubuntu-desktop.iso");
        let out = dir.join("out.png");
        fs::write(&iso, vec![0u8; 4096]).expect("写入测试非游戏 ISO 失败");

        let res = generate_thumbnail(&iso.display().to_string(), &out, 256);
        assert!(res.is_err());
        assert!(!out.exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
