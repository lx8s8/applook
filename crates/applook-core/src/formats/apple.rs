//! Apple 生态应用包解析器（全面参考 QLAppBundle）：
//! 支持 .ipa / .tipa / .xcarchive / .appex / .mobileprovision

use std::fs;
use std::io::{Read, Seek};
use std::path::Path;

use chrono::{DateTime, Utc};
use plist::{Dictionary, Value};
use zip::ZipArchive;

use super::certs::{compute_expire_status, parse_der_certificate};
use super::{read_zip_entry, zip_entry_names};
use crate::icon::is_supported_raster;
use crate::model::{
    ExpireStatus, ItunesMetadata, KeyValue, PackageInfo, ProvisioningInfo,
};

/// 解析压缩格式 Apple 包（.ipa / .tipa，或打包为 ZIP 的 .xcarchive / .appex）
pub fn inspect_apple_zip<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);

    // 1. 定位主应用目录前缀（Payload/<App>.app/ 或 Products/Applications/<App>.app/ 或 *.appex/）
    let app_prefix = find_apple_bundle_prefix(&entries);

    // 2. 如果是 .xcarchive，先读顶层 Info.plist 获取 Archive 备注与元数据
    if let Some(root_plist_path) = entries
        .iter()
        .find(|n| n == &"Info.plist" || (n.ends_with(".xcarchive/Info.plist") && n.matches('/').count() == 1))
    {
        if let Some(bytes) = read_zip_entry(zip, root_plist_path, 4 << 20) {
            if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
                parse_xcarchive_root_plist(&dict, info);
            }
        }
    }

    // 3. 解析应用本体的 Info.plist
    if let Some(prefix) = &app_prefix {
        let plist_candidates = [
            format!("{prefix}Info.plist"),
            format!("{prefix}Contents/Info.plist"),
        ];
        for cand in plist_candidates {
            if let Some(bytes) = read_zip_entry(zip, &cand, 4 << 20) {
                if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
                    parse_app_info_plist(&dict, info);
                    // 提取最高清图标（兼容 CgBI PNG，会在 lib.rs 统一归一化）
                    info.icon_png_bytes = extract_icon_from_zip(zip, &entries, prefix, &dict);
                    break;
                }
            }
        }

        // 4. 解析 embedded.mobileprovision
        let prov_candidates = [
            format!("{prefix}embedded.mobileprovision"),
            format!("{prefix}Contents/embedded.mobileprovision"),
        ];
        for cand in prov_candidates {
            if let Some(bytes) = read_zip_entry(zip, &cand, 8 << 20) {
                parse_mobileprovision_bytes(&bytes, info);
                break;
            }
        }

        // 5. 扫描支持语言 (*.lproj)
        collect_lproj_locales(&entries, prefix, info);
    } else {
        info.warnings.push("包内未找到 Info.plist".to_string());
    }

    // 6. 解析 iTunesMetadata.plist（如果存在）
    if let Some(itunes_bytes) = read_zip_entry(zip, "iTunesMetadata.plist", 4 << 20) {
        if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&itunes_bytes) {
            parse_itunes_metadata(&dict, info);
        }
    }

    // 7. 兜底提取 iTunesArtwork（部分旧 IPA 图标仅存于根目录）
    if info.icon_png_bytes.is_none() {
        for art in ["iTunesArtwork@2x", "iTunesArtwork", "iTunesArtwork.png"] {
            if let Some(bytes) = read_zip_entry(zip, art, 8 << 20) {
                if is_supported_raster(&bytes) {
                    info.icon_png_bytes = Some(bytes);
                    break;
                }
            }
        }
    }
}

/// 解析目录型 Apple 包（macOS 上的 .xcarchive 或 .appex bundle 目录）
pub fn inspect_apple_dir(path: &Path, info: &mut PackageInfo) {
    // 1. 如果是 .xcarchive，读取顶层 Info.plist 并定位内层 Products/Applications/*.app
    let top_plist = path.join("Info.plist");
    let mut bundle_dir = path.to_path_buf();

    if top_plist.is_file() {
        if let Ok(bytes) = fs::read(&top_plist) {
            if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
                if dict.contains_key("ApplicationProperties") {
                    parse_xcarchive_root_plist(&dict, info);
                    if let Some(app_rel) = dict
                        .get("ApplicationProperties")
                        .and_then(|v| v.as_dictionary())
                        .and_then(|d| d.get("ApplicationPath"))
                        .and_then(|v| v.as_string())
                    {
                        let candidate = path.join("Products").join(app_rel.trim_start_matches('/'));
                        if candidate.is_dir() {
                            bundle_dir = candidate;
                        }
                    }
                }
            }
        }
    }

    // 2. 读取应用/扩展的 Info.plist
    let info_plist_path = if bundle_dir.join("Info.plist").is_file() {
        bundle_dir.join("Info.plist")
    } else {
        bundle_dir.join("Contents/Info.plist")
    };

    if let Ok(bytes) = fs::read(&info_plist_path) {
        if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
            parse_app_info_plist(&dict, info);
            info.icon_png_bytes = extract_icon_from_dir(&bundle_dir, &dict);
        }
    } else {
        info.warnings.push("未找到 Info.plist".to_string());
    }

    // 3. 读取 embedded.mobileprovision
    for rel in [
        "embedded.mobileprovision",
        "Contents/embedded.mobileprovision",
    ] {
        let p = bundle_dir.join(rel);
        if p.is_file() {
            if let Ok(bytes) = fs::read(&p) {
                parse_mobileprovision_bytes(&bytes, info);
                break;
            }
        }
    }

    // 4. 扫描 .lproj 语言目录
    if let Ok(rd) = fs::read_dir(&bundle_dir) {
        let mut langs = std::collections::BTreeSet::new();
        for entry in rd.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if let Some(lang) = name.strip_suffix(".lproj") {
                    langs.insert(lang.to_string());
                }
            }
        }
        info.supported_locales = langs.into_iter().collect();
    }
}

/// 解析独立的 `.mobileprovision` / `.provisionprofile` 文件
pub fn inspect_mobileprovision_file(path: &Path, info: &mut PackageInfo) {
    if let Ok(bytes) = fs::read(path) {
        parse_mobileprovision_bytes(&bytes, info);
        if let Some(prov) = &info.provisioning {
            info.app_name = prov.profile_name.clone().or_else(|| prov.app_id_name.clone());
            info.package_id = prov.uuid.clone();
            info.publisher = prov.team_name.clone();
        }
    } else {
        info.warnings.push("无法读取 Provisioning Profile 文件".to_string());
    }
}

/// 从 CMS/PKCS#7 包装的 mobileprovision 字节流中提取 XML plist 并解析
pub fn parse_mobileprovision_bytes(bytes: &[u8], info: &mut PackageInfo) {
    let start = find_bytes(bytes, b"<?xml")
        .or_else(|| find_bytes(bytes, b"<plist"));
    let end = find_bytes(bytes, b"</plist>").map(|p| p + b"</plist>".len());
    let (Some(s), Some(e)) = (start, end) else {
        info.warnings
            .push("embedded.mobileprovision 未包含有效 XML plist".to_string());
        return;
    };
    if s >= e || e > bytes.len() {
        return;
    }

    let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes[s..e]) else {
        info.warnings
            .push("embedded.mobileprovision plist 解析失败".to_string());
        return;
    };

    let mut prov = ProvisioningInfo::default();
    prov.profile_name = get_str(&dict, "Name");
    prov.uuid = get_str(&dict, "UUID");
    prov.team_name = get_str(&dict, "TeamName");
    prov.app_id_name = get_str(&dict, "AppIDName");
    prov.provisions_all_devices = dict
        .get("ProvisionsAllDevices")
        .and_then(|v| v.as_boolean())
        .unwrap_or(false);

    if let Some(arr) = dict.get("TeamIdentifier").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(s) = item.as_string() {
                prov.team_ids.push(s.to_string());
            }
        }
    }
    if let Some(arr) = dict.get("Platform").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(s) = item.as_string() {
                prov.platforms.push(s.to_string());
            }
        }
    }
    if let Some(arr) = dict.get("ProvisionedDevices").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(s) = item.as_string() {
                prov.provisioned_devices.push(s.to_string());
            }
        }
    }

    // 创建与过期日期
    if let Some(dt) = get_date(&dict, "CreationDate") {
        prov.creation_date = Some(dt.format("%Y-%m-%d %H:%M UTC").to_string());
    }
    if let Some(dt) = get_date(&dict, "ExpirationDate") {
        prov.expiration_date = Some(dt.format("%Y-%m-%d %H:%M UTC").to_string());
        prov.expire_status = compute_expire_status(dt);
        if prov.expire_status == ExpireStatus::Expired {
            info.warnings
                .push("Provisioning Profile 已过期".to_string());
        }
    }

    // 推导 Profile 类型（参考 QLAppBundle / Apple 官方判定规则）
    let get_task_allow = dict
        .get("Entitlements")
        .and_then(|v| v.as_dictionary())
        .and_then(|e| e.get("get-task-allow"))
        .and_then(|v| v.as_boolean())
        .unwrap_or(false);

    let profile_type = if prov.provisions_all_devices {
        "Enterprise (In-House)"
    } else if !prov.provisioned_devices.is_empty() {
        if get_task_allow {
            "Development"
        } else {
            "Ad-Hoc"
        }
    } else {
        "App Store"
    };
    prov.profile_type = Some(profile_type.to_string());

    // 提取 Entitlements
    if let Some(ent) = dict.get("Entitlements").and_then(|v| v.as_dictionary()) {
        let mut keys: Vec<_> = ent.keys().collect();
        keys.sort();
        for k in keys {
            if let Some(v) = ent.get(k) {
                info.entitlements.push(KeyValue {
                    key: k.clone(),
                    value: format_plist_value(v),
                });
            }
        }
    }

    // 提取开发者证书（DER 数组）
    if let Some(certs) = dict.get("DeveloperCertificates").and_then(|v| v.as_array()) {
        for item in certs {
            if let Some(der) = item.as_data() {
                if let Some(cert_info) = parse_der_certificate(der) {
                    info.certificates.push(cert_info);
                }
            }
        }
    }

    if info.publisher.is_none() {
        info.publisher = prov.team_name.clone();
    }
    info.provisioning = Some(prov);
}

fn parse_xcarchive_root_plist(dict: &Dictionary, info: &mut PackageInfo) {
    if let Some(comment) = get_str(dict, "Comment") {
        if !comment.trim().is_empty() {
            info.archive_comment = Some(comment);
        }
    }
    if let Some(scheme) = get_str(dict, "SchemeName") {
        info.extra_fields.push(KeyValue {
            key: "Xcode Scheme".to_string(),
            value: scheme,
        });
    }
    if let Some(props) = dict
        .get("ApplicationProperties")
        .and_then(|v| v.as_dictionary())
    {
        if info.package_id.is_none() {
            info.package_id = get_str(props, "CFBundleIdentifier");
        }
        if info.version_name.is_none() {
            info.version_name = get_str(props, "CFBundleShortVersionString");
        }
        if info.version_code.is_none() {
            info.version_code = get_str(props, "CFBundleVersion");
        }
        if let Some(identity) = get_str(props, "SigningIdentity") {
            info.extra_fields.push(KeyValue {
                key: "Signing Identity".to_string(),
                value: identity,
            });
        }
    }
}

fn parse_app_info_plist(dict: &Dictionary, info: &mut PackageInfo) {
    info.app_name = get_str(dict, "CFBundleDisplayName")
        .or_else(|| get_str(dict, "CFBundleName"))
        .or_else(|| get_str(dict, "CFBundleExecutable"));
    info.package_id = get_str(dict, "CFBundleIdentifier");
    info.version_name = get_str(dict, "CFBundleShortVersionString");
    info.version_code = get_str(dict, "CFBundleVersion");

    if let Some(min_os) = get_str(dict, "MinimumOSVersion") {
        info.min_os = Some(format!("iOS {min_os}"));
    } else if let Some(min_mac) = get_str(dict, "LSMinimumSystemVersion") {
        info.min_os = Some(format!("macOS {min_mac}"));
    }

    if let Some(sdk) = get_str(dict, "DTSDKName").or_else(|| get_str(dict, "DTPlatformVersion")) {
        info.compile_sdk = Some(sdk);
    }
    if let Some(xcode) = get_str(dict, "DTXcodeBuild") {
        info.extra_fields.push(KeyValue {
            key: "Xcode Build".to_string(),
            value: xcode,
        });
    }
    if let Some(cat) = get_str(dict, "LSApplicationCategoryType") {
        info.extra_fields.push(KeyValue {
            key: "Category".to_string(),
            value: cat,
        });
    }

    // App Extension 类型
    if let Some(ext) = dict.get("NSExtension").and_then(|v| v.as_dictionary()) {
        info.extension_type = get_str(ext, "NSExtensionPointIdentifier");
    }

    // 支持设备家族（UIDeviceFamily）
    if let Some(arr) = dict.get("UIDeviceFamily").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(code) = item.as_signed_integer() {
                let label = match code {
                    1 => "iPhone",
                    2 => "iPad",
                    3 => "Apple TV",
                    4 => "Apple Watch",
                    6 => "Mac Catalyst",
                    7 => "Apple Vision",
                    _ => continue,
                };
                info.device_families.push(label.to_string());
            }
        }
    }

    // 所需设备能力（UIRequiredDeviceCapabilities -> 含 arm64 等架构）
    if let Some(caps) = dict.get("UIRequiredDeviceCapabilities") {
        match caps {
            Value::Array(arr) => {
                for item in arr {
                    if let Some(s) = item.as_string() {
                        if matches!(s, "arm64" | "armv7" | "armv7s" | "x86_64") {
                            info.architectures.push(s.to_string());
                        } else {
                            info.features_required.push(s.to_string());
                        }
                    }
                }
            }
            Value::Dictionary(d) => {
                for (k, v) in d {
                    if v.as_boolean() == Some(true) {
                        if matches!(k.as_str(), "arm64" | "armv7" | "armv7s" | "x86_64") {
                            info.architectures.push(k.clone());
                        } else {
                            info.features_required.push(k.clone());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // App Transport Security (NSAppTransportSecurity)
    if let Some(ats) = dict
        .get("NSAppTransportSecurity")
        .and_then(|v| v.as_dictionary())
    {
        let mut keys: Vec<_> = ats.keys().collect();
        keys.sort();
        for k in keys {
            if let Some(v) = ats.get(k) {
                info.transport_security.push(KeyValue {
                    key: k.clone(),
                    value: format_plist_value(v),
                });
            }
        }
    }

    // iOS 隐私权限说明（NS*UsageDescription）作为可读权限摘要展示
    let mut usage_keys: Vec<_> = dict
        .keys()
        .filter(|k| k.starts_with("NS") && k.ends_with("UsageDescription"))
        .collect();
    usage_keys.sort();
    for k in usage_keys {
        if let Some(desc) = get_str(dict, k) {
            info.permissions.push(format!("{k}: {desc}"));
        }
    }
}

fn parse_itunes_metadata(dict: &Dictionary, info: &mut PackageInfo) {
    let meta = ItunesMetadata {
        item_id: dict
            .get("itemId")
            .and_then(|v| v.as_signed_integer().map(|n| n.to_string()))
            .or_else(|| get_str(dict, "itemId")),
        item_name: get_str(dict, "itemName"),
        artist_name: get_str(dict, "artistName"),
        genre: get_str(dict, "genre"),
        release_date: get_str(dict, "releaseDate"),
        apple_id: get_str(dict, "appleId"),
        purchase_date: get_str(dict, "purchaseDate"),
        price: get_str(dict, "priceDisplay"),
    };
    if info.publisher.is_none() {
        info.publisher = meta.artist_name.clone();
    }
    info.itunes_metadata = Some(meta);
}

fn find_apple_bundle_prefix(entries: &[String]) -> Option<String> {
    // 优先 Payload/*.app/Info.plist
    for e in entries {
        if e.starts_with("Payload/") && e.ends_with(".app/Info.plist") && e.matches('/').count() == 2
        {
            return Some(e.trim_end_matches("Info.plist").to_string());
        }
    }
    // 其次 .xcarchive 内的 Products/Applications/*.app/
    for e in entries {
        if e.contains("Products/Applications/") && e.ends_with(".app/Info.plist") {
            return Some(e.trim_end_matches("Info.plist").to_string());
        }
    }
    // 其次 .appex/
    for e in entries {
        if e.ends_with(".appex/Info.plist") {
            return Some(e.trim_end_matches("Info.plist").to_string());
        }
        if e.ends_with(".appex/Contents/Info.plist") {
            return Some(e.trim_end_matches("Contents/Info.plist").to_string());
        }
    }
    None
}

fn collect_icon_prefixes_from_plist(dict: &Dictionary) -> Vec<String> {
    let mut names = Vec::new();
    for key in ["CFBundleIcons~ipad", "CFBundleIcons"] {
        if let Some(files) = dict
            .get(key)
            .and_then(|v| v.as_dictionary())
            .and_then(|d| d.get("CFBundlePrimaryIcon"))
            .and_then(|v| v.as_dictionary())
            .and_then(|d| d.get("CFBundleIconFiles"))
            .and_then(|v| v.as_array())
        {
            for f in files {
                if let Some(s) = f.as_string() {
                    names.push(s.to_string());
                }
            }
        }
        if let Some(icon_name) = dict
            .get(key)
            .and_then(|v| v.as_dictionary())
            .and_then(|d| d.get("CFBundlePrimaryIcon"))
            .and_then(|v| v.as_dictionary())
            .and_then(|d| d.get("CFBundleIconName"))
            .and_then(|v| v.as_string())
        {
            names.push(icon_name.to_string());
        }
    }
    if let Some(files) = dict.get("CFBundleIconFiles").and_then(|v| v.as_array()) {
        for f in files {
            if let Some(s) = f.as_string() {
                names.push(s.to_string());
            }
        }
    }
    if let Some(s) = get_str(dict, "CFBundleIconFile") {
        names.push(s);
    }
    names.push("AppIcon".to_string());
    names
}

fn extract_icon_from_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    prefix: &str,
    dict: &Dictionary,
) -> Option<Vec<u8>> {
    let icon_names = collect_icon_prefixes_from_plist(dict);
    let mut candidates: Vec<(usize, String)> = Vec::new();

    for e in entries {
        if !e.starts_with(prefix) {
            continue;
        }
        let rel = &e[prefix.len()..];
        // 只匹配应用根目录下的 PNG 图标
        if rel.contains('/') || !rel.to_ascii_lowercase().ends_with(".png") {
            continue;
        }
        let matched = icon_names.iter().any(|base| {
            let b = base.trim_end_matches(".png");
            rel.starts_with(b)
        });
        if matched {
            let score = score_ios_icon_filename(rel);
            candidates.push((score, e.clone()));
        }
    }

    candidates.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    for (_, path) in candidates {
        if let Some(bytes) = read_zip_entry(zip, &path, 8 << 20) {
            if is_supported_raster(&bytes) {
                return Some(bytes);
            }
        }
    }
    None
}

fn extract_icon_from_dir(bundle_dir: &Path, dict: &Dictionary) -> Option<Vec<u8>> {
    let icon_names = collect_icon_prefixes_from_plist(dict);
    let mut candidates = Vec::new();
    let rd = fs::read_dir(bundle_dir).ok()?;
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.to_ascii_lowercase().ends_with(".png") {
            continue;
        }
        let matched = icon_names.iter().any(|base| {
            let b = base.trim_end_matches(".png");
            name.starts_with(b)
        });
        if matched {
            candidates.push((score_ios_icon_filename(name), path));
        }
    }
    candidates.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    for (_, p) in candidates {
        if let Ok(bytes) = fs::read(&p) {
            if is_supported_raster(&bytes) {
                return Some(bytes);
            }
        }
    }
    None
}

fn score_ios_icon_filename(name: &str) -> usize {
    let mut score = 0usize;
    if name.contains("@3x") {
        score += 300;
    } else if name.contains("@2x") {
        score += 200;
    }
    if name.contains("76x76") || name.contains("83.5") {
        score += 90;
    } else if name.contains("60x60") {
        score += 80;
    } else if name.contains("120") || name.contains("180") || name.contains("1024") {
        score += 100;
    }
    score + name.len()
}

fn collect_lproj_locales(entries: &[String], prefix: &str, info: &mut PackageInfo) {
    let mut langs = std::collections::BTreeSet::new();
    for e in entries {
        if let Some(rest) = e.strip_prefix(prefix) {
            if let Some(first) = rest.split('/').next() {
                if let Some(lang) = first.strip_suffix(".lproj") {
                    langs.insert(lang.to_string());
                }
            }
        }
    }
    info.supported_locales = langs.into_iter().collect();
}

fn get_str(dict: &Dictionary, key: &str) -> Option<String> {
    dict.get(key)?.as_string().map(|s| s.to_string())
}

fn get_date(dict: &Dictionary, key: &str) -> Option<DateTime<Utc>> {
    let d = dict.get(key)?.as_date()?;
    let st: std::time::SystemTime = d.into();
    Some(DateTime::<Utc>::from(st))
}

fn format_plist_value(v: &Value) -> String {
    match v {
        Value::Boolean(b) => b.to_string(),
        Value::String(s) => s.clone(),
        Value::Integer(i) => i.to_string(),
        Value::Real(r) => r.to_string(),
        Value::Array(arr) => arr
            .iter()
            .map(format_plist_value)
            .collect::<Vec<_>>()
            .join(", "),
        Value::Dictionary(d) => d
            .iter()
            .map(|(k, v)| format!("{k}: {}", format_plist_value(v)))
            .collect::<Vec<_>>()
            .join("; "),
        Value::Data(bytes) => format!("<{} bytes>", bytes.len()),
        Value::Date(dt) => {
            let st: std::time::SystemTime = (*dt).into();
            DateTime::<Utc>::from(st)
                .format("%Y-%m-%d %H:%M UTC")
                .to_string()
        }
        _ => String::new(),
    }
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}
