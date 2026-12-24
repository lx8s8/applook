//! applook-core：跨平台应用包解析与 QuickLook 预览核心库

pub mod ffi;
pub mod formats;
pub mod i18n;
pub mod icon;
pub mod model;
pub mod render;

use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

use base64::Engine;
use chrono::{DateTime, Local};
use zip::ZipArchive;

use crate::formats::detect_kind;
use crate::icon::normalize_icon_to_png;
use crate::model::{PackageInfo, PackageKind};

/// 判断路径是否为 AppLook 支持的应用包格式
pub fn is_supported_path(path: &Path) -> bool {
    detect_kind(path).is_some()
}

/// 统一解析任意受支持的应用包，返回结构化 PackageInfo
pub fn inspect_path(path: &Path) -> Result<PackageInfo, String> {
    let kind = detect_kind(path)
        .ok_or_else(|| format!("不支持的文件格式: {}", path.display()))?;

    let meta = fs::metadata(path).map_err(|e| format!("读取文件元数据失败: {e}"))?;
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let file_size = if meta.is_dir() {
        dir_total_size(path)
    } else {
        meta.len()
    };

    let mut info = PackageInfo::new(kind, file_name, path.display().to_string(), file_size);
    if let Ok(modified) = meta.modified() {
        let dt: DateTime<Local> = DateTime::from(modified);
        info.modified_at = Some(dt.format("%Y-%m-%d %H:%M:%S").to_string());
    }

    match kind {
        PackageKind::MobileProvision => {
            formats::apple::inspect_mobileprovision_file(path, &mut info);
        }
        PackageKind::XcArchive | PackageKind::AppEx if meta.is_dir() => {
            formats::apple::inspect_apple_dir(path, &mut info);
        }
        _ => {
            if meta.is_dir() {
                return Err("该包格式不支持目录输入".to_string());
            }
            let file = File::open(path).map_err(|e| format!("无法打开文件: {e}"))?;
            let mut zip =
                ZipArchive::new(BufReader::new(file)).map_err(|e| format!("无法解析 ZIP 容器: {e}"))?;

            match kind {
                PackageKind::Apk => {
                    let tail = formats::android::read_apk_tail_for_sig_block(path);
                    formats::android::inspect_apk(&mut zip, tail.as_deref(), &mut info);
                }
                PackageKind::Aab => {
                    formats::android::inspect_aab(&mut zip, &mut info);
                }
                PackageKind::Apkm | PackageKind::Apks | PackageKind::Xapk => {
                    formats::android::inspect_split_bundle(&mut zip, &mut info);
                }
                PackageKind::Ipa
                | PackageKind::Tipa
                | PackageKind::XcArchive
                | PackageKind::AppEx => {
                    formats::apple::inspect_apple_zip(&mut zip, &mut info);
                }
                PackageKind::Hap => {
                    formats::harmony::inspect_hap(&mut zip, &mut info);
                }
                PackageKind::Msix | PackageKind::Appx => {
                    formats::windows_pkg::inspect_msix(&mut zip, &mut info);
                }
                PackageKind::MsixBundle | PackageKind::AppxBundle => {
                    formats::windows_pkg::inspect_msix_bundle(&mut zip, &mut info);
                }
                PackageKind::Nupkg => {
                    formats::windows_pkg::inspect_nupkg(&mut zip, &mut info);
                }
                PackageKind::MobileProvision => unreachable!(),
            }
        }
    }

    // 统一将图标（包括 iOS CgBI PNG / WebP / 超大图）归一化为标准 PNG（最大 256px）
    if let Some(raw_icon) = info.icon_png_bytes.take() {
        if let Some(norm_png) = normalize_icon_to_png(&raw_icon, 256) {
            info.icon_png_base64 = Some(base64::engine::general_purpose::STANDARD.encode(&norm_png));
            info.icon_png_bytes = Some(norm_png);
        }
    }

    Ok(info)
}

/// 解析应用包并直接生成 HTML 预览字符串（自动跟随系统语言）
pub fn render_html_for_path(path: &Path, custom_css: Option<&str>) -> Result<String, String> {
    render_html_for_path_with_lang(path, custom_css, None)
}

/// 解析应用包并按指定语言标识（如 "en" / "zh-Hans" / "ja"）生成本地化 HTML 预览
pub fn render_html_for_path_with_lang(
    path: &Path,
    custom_css: Option<&str>,
    lang: Option<&str>,
) -> Result<String, String> {
    let info = inspect_path(path)?;
    let resolved = i18n::Lang::resolve(lang);
    Ok(render::render_package_html_localized(&info, custom_css, resolved))
}

/// 提取归一化后的标准 PNG 图标字节（供 macOS ThumbnailProvider 与 Windows 图标预览使用）
pub fn extract_icon_png(path: &Path, max_size: u32) -> Result<Option<Vec<u8>>, String> {
    let info = inspect_path(path)?;
    let Some(png) = info.icon_png_bytes else {
        return Ok(None);
    };
    if max_size > 0 && max_size != 256 {
        Ok(normalize_icon_to_png(&png, max_size).or(Some(png)))
    } else {
        Ok(Some(png))
    }
}

/// 递归计算目录包（.xcarchive / .appex）总大小，设置深度限制防止符号链接死循环
fn dir_total_size(root: &Path) -> u64 {
    fn walk(dir: &Path, depth: u8) -> u64 {
        if depth > 12 {
            return 0;
        }
        let Ok(rd) = fs::read_dir(dir) else {
            return 0;
        };
        let mut total = 0u64;
        for entry in rd.flatten() {
            let Ok(md) = entry.metadata() else {
                continue;
            };
            if md.is_file() {
                total = total.saturating_add(md.len());
            } else if md.is_dir() {
                total = total.saturating_add(walk(&entry.path(), depth + 1));
            }
        }
        total
    }
    walk(root, 0)
}
