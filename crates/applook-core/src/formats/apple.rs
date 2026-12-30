//! Apple 生态应用包解析器（融合 QLAppBundle + BinaryExplorer + IPAAuditor + PrivacyManifest 分析能力）：
//! 支持 .ipa / .tipa / .xcarchive / .appex / .mobileprovision，含 Mach-O 加密/PIE/架构体检、Frameworks/PlugIns 扫描与 iOS 17+ 隐私清单

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Read, Seek};
use std::path::Path;

use chrono::{DateTime, Utc};
use plist::{Dictionary, Value};
use zip::ZipArchive;

use super::apple_car::extract_app_icon_from_car;
use super::apple_macho::inspect_macho;
use super::certs::{compute_expire_status, parse_der_certificate};
use super::rules::match_ios_framework;
use super::{read_zip_entry, zip_entry_names};
use crate::icon::is_supported_raster;
use crate::model::{
    format_bytes, EmbeddedExtensionInfo, ExpireStatus, ItunesMetadata, KeyValue, NativeLibInfo,
    PackageInfo, PrivacyManifestInfo, ProvisioningInfo,
};

/// 仅读取 Mach-O 主二进制前 512 KB 用于解析 Fat Header + Load Commands
const MACHO_HEADER_LIMIT: u64 = 512 * 1024;

/// 解析压缩格式 Apple 包（.ipa / .tipa，或打包为 ZIP 的 .xcarchive / .appex）
pub fn inspect_apple_zip<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);
    let app_prefix = find_apple_bundle_prefix(&entries);

    // 1. 如果是 .xcarchive，先读顶层 Info.plist 获取 Archive 备注与元数据
    if let Some(root_plist_path) = entries.iter().find(|n| {
        n == &"Info.plist"
            || (n.ends_with(".xcarchive/Info.plist") && n.matches('/').count() == 1)
    }) {
        if let Some(bytes) = read_zip_entry(zip, root_plist_path, 4 << 20) {
            if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
                parse_xcarchive_root_plist(&dict, info);
            }
        }
    }

    // 2. 解析应用本体 Info.plist + 主 Mach-O + 内嵌 Frameworks / PlugIns / PrivacyInfo
    if let Some(prefix) = &app_prefix {
        let mut executable_name: Option<String> = None;
        let plist_candidates = [
            format!("{prefix}Info.plist"),
            format!("{prefix}Contents/Info.plist"),
        ];
        for cand in plist_candidates {
            if let Some(bytes) = read_zip_entry(zip, &cand, 4 << 20) {
                if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
                    executable_name = get_str(&dict, "CFBundleExecutable");
                    parse_app_info_plist(&dict, info);
                    info.icon_png_bytes = extract_icon_from_zip(zip, &entries, prefix, &dict);
                    break;
                }
            }
        }

        // 3. Mach-O 主二进制安全体检（FairPlay 加密状态、PIE、Swift/ObjC、真实架构切片、动态链接库）
        if let Some(exec) = &executable_name {
            let exec_candidates = [
                format!("{prefix}{exec}"),
                format!("{prefix}Contents/MacOS/{exec}"),
            ];
            for ec in exec_candidates {
                if let Ok(f) = zip.by_name(&ec) {
                    let mut head = Vec::with_capacity(MACHO_HEADER_LIMIT as usize);
                    let _ = f.take(MACHO_HEADER_LIMIT).read_to_end(&mut head);
                    if let Some(macho) = inspect_macho(exec, &head) {
                        apply_macho_analysis(macho, info);
                        break;
                    }
                }
            }
        }

        // 4. 扫描 Frameworks/*.framework 与 *.dylib（对标 LibChecker 的 iOS 动态库分析）
        scan_apple_frameworks_zip(zip, &entries, prefix, info);

        // 5. 扫描内嵌 PlugIns/*.appex 与 Watch/*.app
        scan_apple_embedded_extensions_zip(zip, &entries, prefix, info);

        // 6. 扫描并汇总全部 PrivacyInfo.xcprivacy（iOS 17+ 隐私清单体检）
        scan_privacy_manifests_zip(zip, &entries, prefix, info);

        // 7. 解析 embedded.mobileprovision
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

        // 8. 扫描支持语言 (*.lproj)
        collect_lproj_locales(&entries, prefix, info);
    } else {
        info.warnings.push("包内未找到 Info.plist".to_string());
    }

    // 9. 解析 iTunesMetadata.plist
    if let Some(itunes_bytes) = read_zip_entry(zip, "iTunesMetadata.plist", 4 << 20) {
        if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&itunes_bytes) {
            parse_itunes_metadata(&dict, info);
        }
    }

    // 10. 兜底提取 iTunesArtwork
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

    let info_plist_path = if bundle_dir.join("Info.plist").is_file() {
        bundle_dir.join("Info.plist")
    } else {
        bundle_dir.join("Contents/Info.plist")
    };

    let mut executable_name: Option<String> = None;
    if let Ok(bytes) = fs::read(&info_plist_path) {
        if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
            executable_name = get_str(&dict, "CFBundleExecutable");
            parse_app_info_plist(&dict, info);
            info.icon_png_bytes = extract_icon_from_dir(&bundle_dir, &dict);
        }
    } else {
        info.warnings.push("未找到 Info.plist".to_string());
    }

    // Mach-O 体检
    if let Some(exec) = &executable_name {
        for cand in [bundle_dir.join(exec), bundle_dir.join("Contents/MacOS").join(exec)] {
            if let Ok(f) = fs::File::open(&cand) {
                let mut head = Vec::with_capacity(MACHO_HEADER_LIMIT as usize);
                let _ = f.take(MACHO_HEADER_LIMIT).read_to_end(&mut head);
                if let Some(macho) = inspect_macho(exec, &head) {
                    apply_macho_analysis(macho, info);
                    break;
                }
            }
        }
    }

    // 目录扫描 Frameworks & PrivacyInfo.xcprivacy
    for fw_rel in ["Frameworks", "Contents/Frameworks"] {
        let fw_dir = bundle_dir.join(fw_rel);
        if let Ok(rd) = fs::read_dir(&fw_dir) {
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.ends_with(".framework") || name.ends_with(".dylib") {
                    let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    push_ios_framework_entry(info, &name, sz);
                }
            }
        }
    }
    let priv_file = bundle_dir.join("PrivacyInfo.xcprivacy");
    if let Ok(bytes) = fs::read(&priv_file) {
        let mut pm = PrivacyManifestInfo::default();
        merge_privacy_plist("PrivacyInfo.xcprivacy", &bytes, &mut pm);
        if !pm.files_found.is_empty() {
            info.push_tech_tag("Privacy Manifest ✓");
            info.privacy_manifest = Some(pm);
        }
    }

    // embedded.mobileprovision
    for rel in ["embedded.mobileprovision", "Contents/embedded.mobileprovision"] {
        let p = bundle_dir.join(rel);
        if p.is_file() {
            if let Ok(bytes) = fs::read(&p) {
                parse_mobileprovision_bytes(&bytes, info);
                break;
            }
        }
    }

    if let Ok(rd) = fs::read_dir(&bundle_dir) {
        let mut langs = BTreeSet::new();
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
            info.app_name = prov
                .profile_name
                .clone()
                .or_else(|| prov.app_id_name.clone());
            info.package_id = prov.uuid.clone();
            info.publisher = prov.team_name.clone();
        }
    } else {
        info.warnings
            .push("无法读取 Provisioning Profile 文件".to_string());
    }
}

fn apply_macho_analysis(macho: crate::model::MachoAnalysis, info: &mut PackageInfo) {
    for arch in &macho.architectures {
        if !info.architectures.iter().any(|x| x == arch) {
            info.architectures.push(arch.clone());
        }
    }
    if macho.uses_swift {
        info.push_tech_tag("Swift");
    }
    if macho.uses_objc {
        info.push_tech_tag("ObjC");
    }
    if let Some(pie) = macho.pie {
        if pie {
            info.push_tech_tag("PIE ✓");
        } else {
            info.warnings
                .push("Mach-O 主二进制未启用 PIE (ASLR 保护缺失)".to_string());
        }
    }
    if let Some(enc) = macho.encrypted {
        if enc {
            info.push_tech_tag("FairPlay Encrypted");
        } else {
            info.push_tech_tag("Decrypted (已砸壳)");
        }
    }
    if info.min_os.is_none() {
        info.min_os = macho.min_os_from_binary.clone();
    }
    if info.compile_sdk.is_none() {
        info.compile_sdk = macho.sdk_from_binary.clone();
    }

    // 匹配 Mach-O 链接库中的第三方框架（如 @rpath/Flutter.framework/Flutter）
    for dylib in &macho.linked_dylibs {
        if dylib.starts_with("@rpath/") || dylib.starts_with("@executable_path/") {
            if let Some(seg) = dylib
                .split('/')
                .rfind(|s| s.ends_with(".framework") || s.ends_with(".dylib"))
            {
                if let Some(detail) = match_ios_framework(seg) {
                    let label = detail.label.clone();
                    let cat = detail.category.clone();
                    info.push_rule_detail(detail, seg);
                    if cat == "Framework" {
                        info.push_tech_tag(label);
                    }
                }
            }
        }
    }

    info.macho = Some(macho);
}

fn scan_apple_frameworks_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    prefix: &str,
    info: &mut PackageInfo,
) {
    let fw_prefixes = [
        format!("{prefix}Frameworks/"),
        format!("{prefix}Contents/Frameworks/"),
    ];
    let mut size_map: BTreeMap<String, u64> = BTreeMap::new();

    for e in entries {
        for fwp in &fw_prefixes {
            if let Some(rest) = e.strip_prefix(fwp) {
                if let Some(top) = rest.split('/').next() {
                    if top.ends_with(".framework") || top.ends_with(".dylib") {
                        let sz = zip.by_name(e).map(|f| f.size()).unwrap_or(0);
                        *size_map.entry(top.to_string()).or_insert(0) += sz;
                    }
                }
            }
        }
    }

    for (name, sz) in size_map {
        push_ios_framework_entry(info, &name, sz);
    }
    info.native_libs
        .sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
}

fn push_ios_framework_entry(info: &mut PackageInfo, name: &str, size: u64) {
    let kind_str = if name.ends_with(".framework") {
        "Framework"
    } else {
        "Dylib"
    };
    let mut rule_label = None;
    let mut rule_category = None;
    let mut rule_id = None;
    if let Some(detail) = match_ios_framework(name) {
        let label = detail.label.clone();
        let cat = detail.category.clone();
        let id = info.push_rule_detail(detail, name);
        rule_label = Some(label.clone());
        rule_category = Some(cat.clone());
        rule_id = Some(id);
        if cat == "Framework" {
            info.push_tech_tag(label.clone());
        }
        if cat == "Security"
            && (name.to_ascii_lowercase().contains("frida")
                || name.to_ascii_lowercase().contains("substrate")
                || name.to_ascii_lowercase().contains("ellekit"))
        {
            info.warnings
                .push(format!("检测到注入动态库：{label} ({name})"));
        }
    }
    info.native_libs.push(NativeLibInfo {
        name: name.to_string(),
        abi: kind_str.to_string(),
        size,
        size_human: format_bytes(size),
        format_info: Some(kind_str.to_string()),
        page_16kb_aligned: None,
        alignment_note: None,
        rule_label,
        rule_category,
        rule_id,
    });
}

fn scan_apple_embedded_extensions_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    prefix: &str,
    info: &mut PackageInfo,
) {
    let plugins_prefix = format!("{prefix}PlugIns/");
    let watch_prefix = format!("{prefix}Watch/");
    let mut seen = BTreeSet::new();

    for e in entries {
        let is_ext_plist = (e.starts_with(&plugins_prefix) && e.ends_with(".appex/Info.plist"))
            || (e.starts_with(&watch_prefix) && e.ends_with(".app/Info.plist"));
        if !is_ext_plist || !seen.insert(e.clone()) {
            continue;
        }
        if let Some(bytes) = read_zip_entry(zip, e, 2 << 20) {
            if let Ok(Value::Dictionary(dict)) = plist::from_bytes(&bytes) {
                let fallback_name = e
                    .trim_end_matches("/Info.plist")
                    .rsplit('/')
                    .next()
                    .unwrap_or(e)
                    .to_string();
                let name = get_str(&dict, "CFBundleDisplayName")
                    .or_else(|| get_str(&dict, "CFBundleName"))
                    .unwrap_or(fallback_name);
                let bundle_id = get_str(&dict, "CFBundleIdentifier");
                let ext_point = dict
                    .get("NSExtension")
                    .and_then(|v| v.as_dictionary())
                    .and_then(|d| get_str(d, "NSExtensionPointIdentifier"))
                    .or_else(|| {
                        if e.starts_with(&watch_prefix) {
                            Some("WatchKit App".to_string())
                        } else {
                            None
                        }
                    });
                let version = get_str(&dict, "CFBundleShortVersionString");
                info.embedded_extensions.push(EmbeddedExtensionInfo {
                    name,
                    bundle_id,
                    extension_point: ext_point,
                    version,
                });
            }
        }
    }
}

fn scan_privacy_manifests_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    prefix: &str,
    info: &mut PackageInfo,
) {
    let mut pm = PrivacyManifestInfo::default();
    for e in entries {
        if e.starts_with(prefix) && e.ends_with("PrivacyInfo.xcprivacy") {
            if let Some(bytes) = read_zip_entry(zip, e, 2 << 20) {
                let rel = e.strip_prefix(prefix).unwrap_or(e);
                merge_privacy_plist(rel, &bytes, &mut pm);
            }
        }
    }
    if !pm.files_found.is_empty() {
        info.push_tech_tag(format!("PrivacyInfo ({})", pm.files_found.len()));
        if pm.tracking_enabled == Some(true) {
            info.warnings
                .push("PrivacyInfo.xcprivacy 声明启用了跨应用追踪 (NSPrivacyTracking = true)".to_string());
        }
        info.privacy_manifest = Some(pm);
    }
}

fn merge_privacy_plist(rel_path: &str, bytes: &[u8], pm: &mut PrivacyManifestInfo) {
    let Ok(Value::Dictionary(dict)) = plist::from_bytes(bytes) else {
        return;
    };
    pm.files_found.push(rel_path.to_string());

    if let Some(track) = dict.get("NSPrivacyTracking").and_then(|v| v.as_boolean()) {
        pm.tracking_enabled = Some(pm.tracking_enabled.unwrap_or(false) || track);
    }
    if let Some(domains) = dict.get("NSPrivacyTrackingDomains").and_then(|v| v.as_array()) {
        for d in domains {
            if let Some(s) = d.as_string() {
                if !pm.tracking_domains.iter().any(|x| x == s) {
                    pm.tracking_domains.push(s.to_string());
                }
            }
        }
    }
    if let Some(apis) = dict
        .get("NSPrivacyAccessedAPITypes")
        .and_then(|v| v.as_array())
    {
        for item in apis {
            if let Some(d) = item.as_dictionary() {
                if let Some(cat) = get_str(d, "NSPrivacyAccessedAPIType") {
                    let reasons = d
                        .get("NSPrivacyAccessedAPITypeReasons")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|r| r.as_string())
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    let short_cat = cat.trim_start_matches("NSPrivacyAccessedAPICategory");
                    let entry = if reasons.is_empty() {
                        short_cat.to_string()
                    } else {
                        format!("{short_cat} [{reasons}]")
                    };
                    if !pm.accessed_api_types.iter().any(|x| x == &entry) {
                        pm.accessed_api_types.push(entry);
                    }
                }
            }
        }
    }
    if let Some(data_types) = dict
        .get("NSPrivacyCollectedDataTypes")
        .and_then(|v| v.as_array())
    {
        for item in data_types {
            if let Some(d) = item.as_dictionary() {
                if let Some(dt) = get_str(d, "NSPrivacyCollectedDataType") {
                    let short = dt.trim_start_matches("NSPrivacyCollectedDataType").to_string();
                    if !pm.collected_data_types.iter().any(|x| x == &short) {
                        pm.collected_data_types.push(short);
                    }
                }
            }
        }
    }
}

/// 从 CMS/PKCS#7 包装的 mobileprovision 字节流中提取 XML plist 并解析
pub fn parse_mobileprovision_bytes(bytes: &[u8], info: &mut PackageInfo) {
    let start = find_bytes(bytes, b"<?xml").or_else(|| find_bytes(bytes, b"<plist"));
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

    let mut prov = ProvisioningInfo {
        profile_name: get_str(&dict, "Name"),
        uuid: get_str(&dict, "UUID"),
        team_name: get_str(&dict, "TeamName"),
        app_id_name: get_str(&dict, "AppIDName"),
        provisions_all_devices: dict
            .get("ProvisionsAllDevices")
            .and_then(|v| v.as_boolean())
            .unwrap_or(false),
        ..Default::default()
    };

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

    if let Some(dt) = get_date(&dict, "CreationDate") {
        prov.creation_date = Some(dt.format("%Y-%m-%d %H:%M UTC").to_string());
    }
    if let Some(dt) = get_date(&dict, "ExpirationDate") {
        prov.expiration_date = Some(dt.format("%Y-%m-%d %H:%M UTC").to_string());
        prov.expire_status = compute_expire_status(dt);
        if prov.expire_status == ExpireStatus::Expired {
            info.warnings.push("Provisioning Profile 已过期".to_string());
        }
    }

    let get_task_allow = dict
        .get("Entitlements")
        .and_then(|v| v.as_dictionary())
        .and_then(|e| e.get("get-task-allow"))
        .and_then(|v| v.as_boolean())
        .unwrap_or(false);

    if get_task_allow {
        info.debuggable = Some(true);
        info.warnings
            .push("Entitlements 包含 get-task-allow=true（允许调试附加）".to_string());
    }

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
    if let Some(ext) = dict.get("NSExtension").and_then(|v| v.as_dictionary()) {
        info.extension_type = get_str(ext, "NSExtensionPointIdentifier");
    }

    // URL Schemes (CFBundleURLTypes)
    if let Some(url_types) = dict.get("CFBundleURLTypes").and_then(|v| v.as_array()) {
        for item in url_types {
            if let Some(schemes) = item
                .as_dictionary()
                .and_then(|d| d.get("CFBundleURLSchemes"))
                .and_then(|v| v.as_array())
            {
                for s in schemes {
                    if let Some(str_val) = s.as_string() {
                        if !info.url_schemes.iter().any(|x| x == str_val) {
                            info.url_schemes.push(str_val.to_string());
                        }
                    }
                }
            }
        }
    }

    // 白名单查询 Schemes (LSApplicationQueriesSchemes)
    if let Some(q) = dict
        .get("LSApplicationQueriesSchemes")
        .and_then(|v| v.as_array())
    {
        for s in q {
            if let Some(str_val) = s.as_string() {
                info.query_schemes.push(str_val.to_string());
            }
        }
    }

    // 后台模式 (UIBackgroundModes)
    if let Some(bg) = dict.get("UIBackgroundModes").and_then(|v| v.as_array()) {
        for s in bg {
            if let Some(str_val) = s.as_string() {
                info.background_modes.push(str_val.to_string());
            }
        }
    }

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

    if let Some(caps) = dict.get("UIRequiredDeviceCapabilities") {
        match caps {
            Value::Array(arr) => {
                for item in arr {
                    if let Some(s) = item.as_string() {
                        if matches!(s, "arm64" | "armv7" | "armv7s" | "x86_64") {
                            if !info.architectures.iter().any(|x| x == s) {
                                info.architectures.push(s.to_string());
                            }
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
                            if !info.architectures.iter().any(|x| x == k) {
                                info.architectures.push(k.clone());
                            }
                        } else {
                            info.features_required.push(k.clone());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if let Some(ats) = dict
        .get("NSAppTransportSecurity")
        .and_then(|v| v.as_dictionary())
    {
        let mut keys: Vec<_> = ats.keys().collect();
        keys.sort();
        for k in keys {
            if let Some(v) = ats.get(k) {
                if k == "NSAllowsArbitraryLoads" && v.as_boolean() == Some(true) {
                    info.warnings.push(
                        "NSAllowsArbitraryLoads=true（已全局关闭 ATS 明文 HTTP 拦截）".to_string(),
                    );
                }
                info.transport_security.push(KeyValue {
                    key: k.clone(),
                    value: format_plist_value(v),
                });
            }
        }
    }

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
    for e in entries {
        if e.starts_with("Payload/") && e.ends_with(".app/Info.plist") && e.matches('/').count() == 2
        {
            return Some(e.trim_end_matches("Info.plist").to_string());
        }
    }
    for e in entries {
        if e.contains("Products/Applications/") && e.ends_with(".app/Info.plist") {
            return Some(e.trim_end_matches("Info.plist").to_string());
        }
    }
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
        if rel.contains('/') || !rel.to_ascii_lowercase().ends_with(".png") {
            continue;
        }
        let matched = icon_names.iter().any(|base| {
            let b = base.trim_end_matches(".png");
            rel.starts_with(b)
        });
        if matched {
            candidates.push((score_ios_icon_filename(rel), e.clone()));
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

    // 兜底：从现代 Xcode Assets.car (BOM/CAR) 提取高分辨率 AppIcon
    for car_rel in [
        format!("{prefix}Assets.car"),
        format!("{prefix}Contents/Resources/Assets.car"),
    ] {
        if let Some(car_bytes) = read_zip_entry(zip, &car_rel, 48 << 20) {
            if let Some(png) = extract_app_icon_from_car(&car_bytes, &icon_names) {
                return Some(png);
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

    // 目录包兜底：从 Assets.car 提取
    for car_path in [
        bundle_dir.join("Assets.car"),
        bundle_dir.join("Contents/Resources/Assets.car"),
    ] {
        if car_path.is_file() {
            if let Ok(md) = fs::metadata(&car_path) {
                if md.len() <= (48 << 20) {
                    if let Ok(car_bytes) = fs::read(&car_path) {
                        if let Some(png) = extract_app_icon_from_car(&car_bytes, &icon_names) {
                            return Some(png);
                        }
                    }
                }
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
    let mut langs = BTreeSet::new();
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
