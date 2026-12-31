//! applook-core：跨平台应用包解析与 QuickLook 预览核心库

pub mod diff;
pub mod ffi;
pub mod formats;
pub mod host_ops;
pub mod i18n;
pub mod icon;
pub mod model;
pub mod net;
pub mod rename;
pub mod render;
pub mod render_game;
pub mod switch_cache;
pub mod thumb;
pub mod updater;

pub use switch_cache::set_switch_cache_dir;

use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;

use base64::Engine;
use chrono::{DateTime, Local};
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::formats::detect_kind;
use crate::icon::normalize_icon_to_png;
use crate::model::{PackageInfo, PackageKind};

/// 自动计算全文件 SHA-256 的体积上限（512 MB）：避免 5GB~100GB 游戏包触发 QuickLook 卡顿超时
const AUTO_SHA256_MAX_BYTES: u64 = 512 << 20;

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
    if meta.is_file() && file_size <= AUTO_SHA256_MAX_BYTES {
        info.file_sha256 = compute_file_sha256(path);
    }

    match kind {
        PackageKind::MobileProvision => {
            formats::apple::inspect_mobileprovision_file(path, &mut info);
        }
        PackageKind::Deb => {
            formats::deb::inspect_deb_file(path, &mut info);
        }
        PackageKind::Pkg => {
            formats::pkg_xar::inspect_pkg_file(path, &mut info);
        }
        PackageKind::Ps5Pkg | PackageKind::Ps4Pkg => {
            formats::game_ps::inspect_ps4_or_ps5_pkg(path, &mut info);
        }
        PackageKind::Ps3Pkg => {
            formats::game_ps::inspect_ps3_pkg(path, &mut info);
        }
        PackageKind::Ps5Exfat => {
            formats::game_ps::inspect_ps5_exfat(path, &mut info);
        }
        PackageKind::Ps5Ffpfsc => {
            formats::game_disc::inspect_ps5_ffpfsc(path, &mut info);
        }
        PackageKind::Ps5Folder => {
            formats::game_disc::inspect_ps5_folder(path, &mut info);
        }
        PackageKind::Ps3Folder => {
            formats::game_disc::inspect_ps3_folder(path, &mut info);
        }
        PackageKind::Ps3Iso => {
            formats::game_disc::inspect_ps3_iso(path, &mut info);
        }
        PackageKind::Ps2Iso => {
            formats::game_disc::inspect_ps2_iso(path, &mut info);
        }
        PackageKind::SwitchNsp => {
            formats::game_switch::inspect_switch_nsp(path, &mut info);
        }
        PackageKind::SwitchXci => {
            formats::game_switch::inspect_switch_xci(path, &mut info);
        }
        PackageKind::WiiuFolder => {
            formats::game_disc::inspect_wiiu_folder(path, &mut info);
        }
        PackageKind::Xbox360Pkg if meta.is_dir() => {
            formats::game_disc::inspect_xbox360_god_folder(path, &mut info);
        }
        PackageKind::Xbox360Pkg => {
            formats::game_xbox::inspect_xbox360_file(path, &mut info);
        }
        PackageKind::Xbox360Iso => {
            formats::game_disc::inspect_xbox360_iso(path, &mut info);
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
                    let sig_block = formats::android::read_apk_signing_block(path);
                    formats::android::inspect_apk(&mut zip, sig_block.as_deref(), &mut info);
                }
                PackageKind::Aab => {
                    formats::android::inspect_aab(&mut zip, &mut info);
                }
                PackageKind::Apkm | PackageKind::Apks | PackageKind::Xapk => {
                    formats::android::inspect_split_bundle(&mut zip, &mut info);
                }
                PackageKind::Aar => {
                    formats::aar::inspect_aar(&mut zip, &mut info);
                }
                PackageKind::Ipa
                | PackageKind::Tipa
                | PackageKind::XcArchive
                | PackageKind::AppEx => {
                    formats::apple::inspect_apple_zip(&mut zip, &mut info);
                }
                PackageKind::Hap | PackageKind::Hsp => {
                    formats::harmony::inspect_hap(&mut zip, &mut info);
                }
                PackageKind::HarmonyApp => {
                    formats::harmony::inspect_harmony_app(&mut zip, &mut info);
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
                PackageKind::MobileProvision
                | PackageKind::Deb
                | PackageKind::Pkg
                | PackageKind::Ps5Pkg
                | PackageKind::Ps4Pkg
                | PackageKind::Ps3Pkg
                | PackageKind::Ps5Exfat
                | PackageKind::Ps5Ffpfsc
                | PackageKind::Ps5Folder
                | PackageKind::Ps3Folder
                | PackageKind::Ps3Iso
                | PackageKind::Ps2Iso
                | PackageKind::SwitchNsp
                | PackageKind::SwitchXci
                | PackageKind::WiiuFolder
                | PackageKind::Xbox360Pkg
                | PackageKind::Xbox360Iso => unreachable!(),
            }
            info.size_breakdown = formats::breakdown::compute_size_breakdown(&mut zip, kind);
        }
    }

    // 统一对所有平台权限进行离线风险分级（High / Medium / Normal）
    if !info.permissions.is_empty() {
        info.permission_details = formats::permissions::classify_permissions(&info.permissions);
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

/// 解析应用包并生成结构化 Markdown 审计报告
pub fn render_markdown_for_path_with_lang(path: &Path, lang: Option<&str>) -> Result<String, String> {
    let info = inspect_path(path)?;
    let resolved = i18n::Lang::resolve(lang);
    Ok(diff::render_package_markdown(&info, resolved))
}

/// 对比两个应用包并返回结构化 PackageDiff
pub fn diff_paths(old_path: &Path, new_path: &Path) -> Result<diff::PackageDiff, String> {
    let old = inspect_path(old_path)?;
    let new = inspect_path(new_path)?;
    Ok(diff::diff_packages(&old, &new))
}

/// 对比两个应用包并直接渲染为本地化 HTML 对比视图
pub fn render_diff_html_for_paths_with_lang(
    old_path: &Path,
    new_path: &Path,
    custom_css: Option<&str>,
    lang: Option<&str>,
) -> Result<String, String> {
    let d = diff_paths(old_path, new_path)?;
    let resolved = i18n::Lang::resolve(lang);
    Ok(diff::render_diff_html(&d, custom_css, resolved))
}

/// 提取归一化后的标准 PNG 图标字节（供 macOS ThumbnailProvider 与 Windows 图标预览使用）
pub fn extract_icon_png(path: &Path, max_size: u32) -> Result<Option<Vec<u8>>, String> {
    let meta = fs::metadata(path).map_err(|e| format!("读取文件元数据失败: {e}"))?;
    if meta.is_file() {
        let ext_lower = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext_lower == "iso" {
            return Ok(formats::game_disc::extract_game_iso_or_folder_icon(
                path, max_size,
            ));
        }
        if ext_lower == "nsp" || ext_lower == "xci" {
            return Ok(formats::game_switch::extract_switch_icon_from_path(
                path, max_size,
            ));
        }
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("package.apk");
        if let Ok(file) = File::open(path) {
            // 优先走跳过全包 SHA-256 与体积分解的极速流式提取路径
            if let Ok(opt) = extract_icon_png_from_reader(file_name, BufReader::new(file), max_size)
            {
                return Ok(opt);
            }
        }
    }
    if meta.is_dir() {
        if let Some(ic) = formats::game_disc::extract_game_iso_or_folder_icon(path, max_size) {
            return Ok(Some(ic));
        }
    }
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

/// 直接从 `Read + Seek` 流（例如 Windows AppContainer 沙箱传入的 `IStream`）纯内存提取图标 PNG，
/// 全程零磁盘临时文件、跳过全包 SHA-256 与体积分解，适配大体积应用包与游戏包毫秒级出图
pub fn extract_icon_png_from_reader<R: Read + std::io::Seek>(
    file_name: &str,
    mut reader: R,
    max_size: u32,
) -> Result<Option<Vec<u8>>, String> {
    let kind = formats::detect_kind_by_name(file_name, true)
        .ok_or_else(|| format!("不支持的文件格式: {file_name}"))?;

    // DEB / MobileProvision 无内嵌图标，直接返回 None 走格式徽章回退
    if matches!(kind, PackageKind::Deb | PackageKind::MobileProvision) {
        return Ok(None);
    }

    // PlayStation PKG / exFAT：通过魔数识别游戏包并提取 icon0.png（macOS XAR .pkg 自动返回 None）
    if matches!(
        kind,
        PackageKind::Pkg
            | PackageKind::Ps5Pkg
            | PackageKind::Ps4Pkg
            | PackageKind::Ps3Pkg
            | PackageKind::Ps5Exfat
    ) {
        return Ok(formats::game_ps::extract_ps_icon_from_reader(reader, max_size));
    }

    if kind == PackageKind::Ps5Ffpfsc {
        return Ok(formats::game_disc::extract_ffpfsc_icon_from_reader(
            reader, max_size,
        ));
    }

    if matches!(
        kind,
        PackageKind::Ps5Folder
            | PackageKind::Ps3Folder
            | PackageKind::Ps3Iso
            | PackageKind::Ps2Iso
            | PackageKind::WiiuFolder
            | PackageKind::Xbox360Iso
    ) {
        return Ok(None);
    }

    if matches!(kind, PackageKind::SwitchNsp | PackageKind::SwitchXci) {
        return Ok(formats::game_switch::extract_switch_icon_from_reader(
            reader, file_name, max_size,
        ));
    }

    if kind == PackageKind::Xbox360Pkg {
        return Ok(formats::game_xbox::extract_xbox360_icon_from_reader(
            reader, max_size,
        ));
    }

    let mut zip = ZipArchive::new(&mut reader).map_err(|e| format!("无法解析 ZIP 容器: {e}"))?;
    let mut info = PackageInfo::new(kind, file_name.to_string(), file_name.to_string(), 0);

    match kind {
        PackageKind::Apk => formats::android::inspect_apk(&mut zip, None, &mut info),
        PackageKind::Aab => formats::android::inspect_aab(&mut zip, &mut info),
        PackageKind::Apkm | PackageKind::Apks | PackageKind::Xapk => {
            formats::android::inspect_split_bundle(&mut zip, &mut info)
        }
        PackageKind::Aar => formats::aar::inspect_aar(&mut zip, &mut info),
        PackageKind::Ipa | PackageKind::Tipa | PackageKind::XcArchive | PackageKind::AppEx => {
            formats::apple::inspect_apple_zip(&mut zip, &mut info)
        }
        PackageKind::Hap | PackageKind::Hsp => formats::harmony::inspect_hap(&mut zip, &mut info),
        PackageKind::HarmonyApp => formats::harmony::inspect_harmony_app(&mut zip, &mut info),
        PackageKind::Msix | PackageKind::Appx => {
            formats::windows_pkg::inspect_msix(&mut zip, &mut info)
        }
        PackageKind::MsixBundle | PackageKind::AppxBundle => {
            formats::windows_pkg::inspect_msix_bundle(&mut zip, &mut info)
        }
        PackageKind::Nupkg => formats::windows_pkg::inspect_nupkg(&mut zip, &mut info),
        PackageKind::Deb
        | PackageKind::Pkg
        | PackageKind::MobileProvision
        | PackageKind::Ps5Pkg
        | PackageKind::Ps4Pkg
        | PackageKind::Ps3Pkg
        | PackageKind::Ps5Exfat
        | PackageKind::Ps5Ffpfsc
        | PackageKind::Ps5Folder
        | PackageKind::Ps3Folder
        | PackageKind::Ps3Iso
        | PackageKind::Ps2Iso
        | PackageKind::SwitchNsp
        | PackageKind::SwitchXci
        | PackageKind::WiiuFolder
        | PackageKind::Xbox360Pkg
        | PackageKind::Xbox360Iso => unreachable!(),
    }

    let target_px = if max_size > 0 { max_size } else { 256 };
    match info.icon_png_bytes {
        Some(raw) => Ok(normalize_icon_to_png(&raw, target_px)),
        None => Ok(None),
    }
}

/// 流式计算文件 SHA-256 哈希（64 KB 缓冲，避免整包读入内存）
fn compute_file_sha256(path: &Path) -> Option<String> {
    let mut f = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Some(digest.iter().map(|b| format!("{b:02x}")).collect())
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
