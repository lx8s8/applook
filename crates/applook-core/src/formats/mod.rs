pub mod aar;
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
pub mod harmony_index;
pub mod harmony;
pub mod permissions;
pub mod pkg_xar;
pub mod rules;
pub mod windows_pkg;

use std::io::{Read, Seek};
use std::path::Path;

use zip::ZipArchive;

use crate::model::PackageKind;

/// 单个清单/资源表读取上限（64 MB，防止恶意 ZIP 炸弹耗尽 QuickLook 沙箱内存）
pub const MAX_RESOURCE_BYTES: u64 = 64 << 20;

/// 分包容器内嵌主 base.apk 的最大内存读取上限（128 MB）
pub const MAX_EMBEDDED_APK_BYTES: u64 = 128 << 20;

/// 根据路径扩展名识别应用包类型（兼容微信下载后缀 `.apk.1` / `.hap.1`）
pub fn detect_kind(path: &Path) -> Option<PackageKind> {
    let file_name = path.file_name()?.to_str()?;
    detect_kind_by_name(file_name, path.is_file())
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
