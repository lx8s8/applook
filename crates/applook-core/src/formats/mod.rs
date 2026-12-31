pub mod aar;
pub mod aes128;
pub mod android;
pub mod android_arsc;
pub mod android_axml;
pub mod android_elf;
pub mod android_proto;
pub mod android_vector;
pub mod apk_sigblock;
pub mod apple;
pub mod apple_car;
pub mod apple_macho;
pub mod breakdown;
pub mod certs;
pub mod deb;
pub mod game_disc;
pub mod game_ps;
pub mod game_switch;
pub mod game_xbox;
pub mod harmony_index;
pub mod harmony;
pub mod permissions;
pub mod pkg_xar;
pub mod registry;
pub mod rules;
pub mod windows_pkg;

use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

use zip::ZipArchive;

use crate::model::PackageKind;

/// 单个清单/资源表读取上限（64 MB，防止恶意 ZIP 炸弹耗尽 QuickLook 沙箱内存）
pub const MAX_RESOURCE_BYTES: u64 = 64 << 20;

/// 分包容器内嵌主 base.apk 的最大内存读取上限（128 MB）
pub const MAX_EMBEDDED_APK_BYTES: u64 = 128 << 20;

/// 根据路径扩展名 + 文件头魔数精准识别应用包、主机游戏包、光盘 ISO 与解包游戏目录
/// - 兼容微信下载后缀 `.apk.1` / `.hap.1`
/// - 对 `.pkg` 读文件头 16 字节精准区分 macOS XAR (`xar!`) 与 PS5 (`\x7fFIH`/`\x7fLIH`) / PS4 (`\x7fCNT`) / PS3 (`\x7fPKG`)
/// - 对 `.iso` 仅当命中 PS2 / PS3 / Xbox 360 游戏盘魔数时识别，绝不劫持普通系统或数据 ISO
/// - 对目录自动识别 `.xcarchive`/`.appex` 及 PS5 App / PS3 / Wii U NUS / Xbox 360 GOD 游戏目录
pub fn detect_kind(path: &Path) -> Option<PackageKind> {
    let file_name = path.file_name()?.to_str()?;
    let is_file = path.is_file();
    if path.is_dir() {
        if let Some(base) = detect_kind_by_name(file_name, false) {
            return Some(base);
        }
        return game_disc::detect_game_folder_kind(path);
    }

    let base = detect_kind_by_name(file_name, is_file);
    match base {
        Some(PackageKind::Pkg) => {
            if let Ok(mut f) = File::open(path) {
                let mut head = [0u8; 16];
                let n = f.read(&mut head).unwrap_or(0);
                return Some(game_ps::sniff_pkg_kind_from_head(&head[..n]));
            }
            Some(PackageKind::Pkg)
        }
        Some(other) => Some(other),
        None => {
            let lower = file_name.to_ascii_lowercase();
            if lower.ends_with(".iso") {
                return game_disc::detect_game_iso_kind(path);
            }
            if Path::new(file_name).extension().is_none() {
                if let Ok(mut f) = File::open(path) {
                    let mut head = [0u8; 16];
                    let n = f.read(&mut head).unwrap_or(0);
                    if n >= 4 && game_xbox::is_xbox360_magic(&head[..n]) {
                        return Some(PackageKind::Xbox360Pkg);
                    }
                }
            }
            None
        }
    }
}

/// 仅根据文件名识别应用包类型（供 Windows IStream 等无路径流式场景使用）
pub fn detect_kind_by_name(file_name: &str, is_regular_file: bool) -> Option<PackageKind> {
    let lower_name = file_name.to_ascii_lowercase();

    if lower_name.ends_with(".apk.1") {
        return Some(PackageKind::Apk);
    }
    if lower_name.ends_with(".hap.1") {
        return Some(PackageKind::Hap);
    }

    let ext = Path::new(&lower_name).extension()?.to_str()?;
    match ext {
        "apk" => Some(PackageKind::Apk),
        "aab" => Some(PackageKind::Aab),
        "apkm" => Some(PackageKind::Apkm),
        "apks" => Some(PackageKind::Apks),
        "xapk" => Some(PackageKind::Xapk),
        "ipa" => Some(PackageKind::Ipa),
        "tipa" => Some(PackageKind::Tipa),
        "xcarchive" => Some(PackageKind::XcArchive),
        "appex" => Some(PackageKind::AppEx),
        "mobileprovision" | "provisionprofile" => Some(PackageKind::MobileProvision),
        "hap" => Some(PackageKind::Hap),
        "msix" => Some(PackageKind::Msix),
        "appx" => Some(PackageKind::Appx),
        "msixbundle" => Some(PackageKind::MsixBundle),
        "appxbundle" => Some(PackageKind::AppxBundle),
        "nupkg" | "snupkg" => Some(PackageKind::Nupkg),
        "hsp" => Some(PackageKind::Hsp),
        "aar" => Some(PackageKind::Aar),
        "deb" => Some(PackageKind::Deb),
        "pkg" if is_regular_file => Some(PackageKind::Pkg),
        "nsp" if is_regular_file => Some(PackageKind::SwitchNsp),
        "xci" if is_regular_file => Some(PackageKind::SwitchXci),
        "exfat" if is_regular_file => Some(PackageKind::Ps5Exfat),
        "ffpfsc" if is_regular_file => Some(PackageKind::Ps5Ffpfsc),
        "xex" if is_regular_file => Some(PackageKind::Xbox360Pkg),
        // 鸿蒙 .app 为 ZIP 文件；macOS .app 为目录，不会命中
        "app" if is_regular_file => Some(PackageKind::HarmonyApp),
        _ => None,
    }
}

/// 安全按需读取 ZIP 内单个文件（受 max_bytes 上限约束，绝不解压到磁盘）
pub fn read_zip_entry<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    name: &str,
    max_bytes: u64,
) -> Option<Vec<u8>> {
    let f = zip.by_name(name).ok()?;
    if f.size() > max_bytes {
        return None;
    }
    let mut buf = Vec::with_capacity((f.size() as usize).min(1024 * 1024));
    f.take(max_bytes + 1).read_to_end(&mut buf).ok()?;
    if (buf.len() as u64) > max_bytes {
        return None;
    }
    Some(buf)
}

/// 枚举 ZIP 内所有条目路径
pub fn zip_entry_names<R: Read + Seek>(zip: &ZipArchive<R>) -> Vec<String> {
    zip.file_names().map(|s| s.to_string()).collect()
}
