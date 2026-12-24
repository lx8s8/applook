//! Android 生态应用包解析器（深度参考 LibChecker & LibChecker-Rules）：
//! 支持 APK / APK.1 / AAB / APKM / APKS / XAPK，含 ELF 16KB 页对齐、.so 规则识别、加固检测、组件明细与 AGP/Kotlin/Compose 特征。

use std::collections::BTreeSet;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use zip::{CompressionMethod, ZipArchive};

use super::android_arsc::{extract_locales, lookup_resource_values};
use super::android_axml::{parse_axml, AxmlEvent};
use super::android_elf::inspect_elf_header;
use super::android_proto::{lookup_proto_resources, parse_proto_xml_node, ProtoXmlElement};
use super::android_vector::{
    composite_adaptive_icon, parse_hex_color, rasterize_svg_to_png, tree_from_axml,
    tree_from_proto, vector_xml_to_svg, IconLayer, VecXmlNode,
};
use super::apk_sigblock::{parse_signing_block, read_signing_block};
use super::certs::{extract_pkcs7_certificates, parse_der_certificate};
use super::rules::{
    match_android_component, match_android_native_lib, match_well_known_feature,
    rules_version_label,
};
use super::{read_zip_entry, zip_entry_names, MAX_EMBEDDED_APK_BYTES, MAX_RESOURCE_BYTES};
use crate::icon::is_supported_raster;
use crate::model::{
    format_bytes, ComponentInfo, KeyValue, NativeLibInfo, PackageInfo, PackageKind,
};

/// 解析标准 APK（及 `.apk.1`）
pub fn inspect_apk<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    sig_block: Option<&[u8]>,
    info: &mut PackageInfo,
) {
    // 1. 解析二进制 AndroidManifest.xml（含四大组件明细、exported 与安全标志）
    let mut label_ref: Option<u32> = None;
    let mut icon_refs: Vec<u32> = Vec::new();
    let mut min_sdk: Option<String> = None;
    let mut target_sdk: Option<String> = None;
    let mut compile_sdk: Option<String> = None;

    if let Some(manifest_bytes) = read_zip_entry(zip, "AndroidManifest.xml", MAX_RESOURCE_BYTES) {
        if let Some(events) = parse_axml(&manifest_bytes) {
            extract_manifest_from_axml(
                &events,
                info,
                &mut label_ref,
                &mut icon_refs,
                &mut min_sdk,
                &mut target_sdk,
                &mut compile_sdk,
            );
        } else {
            info.warnings
                .push("AndroidManifest.xml 二进制解析失败（可能经过加固或非标准压缩）".to_string());
        }
    } else {
        info.warnings
            .push("包内未找到 AndroidManifest.xml".to_string());
    }

    apply_android_sdks(info, min_sdk, target_sdk, compile_sdk);

    // 2. 读取 resources.arsc 解析真实多语言应用名、语言列表与高密度图标
    let arsc = read_zip_entry(zip, "resources.arsc", MAX_RESOURCE_BYTES);
    if let Some(arsc_bytes) = &arsc {
        if info.app_name.is_none() {
            if let Some(id) = label_ref {
                info.app_name = pick_best_arsc_string(arsc_bytes, id);
            }
        }
        let locales = extract_locales(arsc_bytes);
        if !locales.is_empty() {
            info.supported_locales = locales;
        }
        for &id in &icon_refs {
            if let Some((icon_bytes, icon_svg)) = resolve_arsc_icon(zip, arsc_bytes, id, 0) {
                info.icon_png_bytes = Some(icon_bytes);
                info.icon_svg = icon_svg;
                break;
            }
        }
    }

    // 3. 深度扫描 ZIP 目录：原生库 ELF 16KB 对齐、SDK/加固规则、DEX/AGP/Kotlin/Compose/Xposed 特征
    let entries = zip_entry_names(zip);
    analyze_android_native_libs(zip, &entries, "", info);
    analyze_android_archive_features(zip, &entries, "", info);

    if info.icon_png_bytes.is_none() {
        info.icon_png_bytes = fallback_android_icon(zip, &entries, "");
    }

    // 4. 探测签名方案与提取证书
    detect_apk_signatures(zip, &entries, sig_block, info);
}

/// 解析 Android App Bundle (`.aab`)
pub fn inspect_aab<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);

    // 收集动态功能模块名（所有含 `<module>/manifest/AndroidManifest.xml` 的顶层目录）
    let mut modules = BTreeSet::new();
    for name in &entries {
        if let Some(prefix) = name.strip_suffix("/manifest/AndroidManifest.xml") {
            if !prefix.contains('/') {
                modules.insert(prefix.to_string());
            }
        }
    }
    info.split_modules = modules.into_iter().collect();
    if info.split_modules.len() > 1 {
        info.push_tech_tag("Dynamic Feature Modules");
    }

    // 1. 解析 Protobuf 编码的 base/manifest/AndroidManifest.xml
    let mut label_ref_id: Option<u32> = None;
    let mut label_ref_name: Option<(String, String)> = None;
    let mut icon_ref_id: Option<u32> = None;
    let mut icon_ref_name: Option<(String, String)> = None;
    let mut min_sdk: Option<String> = None;
    let mut target_sdk: Option<String> = None;
    let mut compile_sdk: Option<String> = None;

    if let Some(pb_manifest) =
        read_zip_entry(zip, "base/manifest/AndroidManifest.xml", MAX_RESOURCE_BYTES)
    {
        if let Some(root) = parse_proto_xml_node(&pb_manifest) {
            extract_manifest_from_proto(
                &root,
                info,
                &mut label_ref_id,
                &mut label_ref_name,
                &mut icon_ref_id,
                &mut icon_ref_name,
                &mut min_sdk,
                &mut target_sdk,
                &mut compile_sdk,
            );
        } else {
            info.warnings
                .push("base/manifest/AndroidManifest.xml Protobuf 解析失败".to_string());
        }
    } else {
        info.warnings
            .push("AAB 包内未找到 base/manifest/AndroidManifest.xml".to_string());
    }

    apply_android_sdks(info, min_sdk, target_sdk, compile_sdk);

    // 2. 解析 base/resources.pb 获取应用名与高密度图标路径
    if let Some(pb_res) = read_zip_entry(zip, "base/resources.pb", MAX_RESOURCE_BYTES) {
        if info.app_name.is_none() && (label_ref_id.is_some() || label_ref_name.is_some()) {
            let name_pair = label_ref_name
                .as_ref()
                .map(|(t, n)| (t.as_str(), n.as_str()));
            let vals = lookup_proto_resources(&pb_res, label_ref_id, name_pair);
            info.app_name = vals
                .into_iter()
                .filter_map(|v| Some((v.locale, v.text?)))
                .min_by_key(|(loc, _)| match loc.as_str() {
                    "" => 0,
                    "zh" | "zh-CN" => 1,
                    "en" => 2,
                    _ => 3,
                })
                .map(|(_, s)| s);
        }

        if icon_ref_id.is_some() || icon_ref_name.is_some() {
            let name_pair = icon_ref_name
                .as_ref()
                .map(|(t, n)| (t.as_str(), n.as_str()));
            if let Some((icon_bytes, icon_svg)) =
                resolve_aab_icon(zip, &pb_res, icon_ref_id, name_pair, 0)
            {
                info.icon_png_bytes = Some(icon_bytes);
                info.icon_svg = icon_svg;
            }
        }
    }

    // 3. 扫描 AAB 原生库 (base/lib/)、ELF 16KB 对齐、DEX/AGP/Kotlin 特征与兜底图标
    analyze_android_native_libs(zip, &entries, "base/", info);
    analyze_android_archive_features(zip, &entries, "base/", info);
    if info.icon_png_bytes.is_none() {
        info.icon_png_bytes = fallback_android_icon(zip, &entries, "base/");
    }

    // 4. 检测 JAR 签名证书
    detect_apk_signatures(zip, &entries, None, info);
}

/// 解析 Android 分包容器（`.apkm` / `.apks` / `.xapk`）
pub fn inspect_split_bundle<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);
    info.push_tech_tag("Split APKs");

    let mut inner_apks: Vec<String> = entries
        .iter()
        .filter(|n| n.to_ascii_lowercase().ends_with(".apk"))
        .cloned()
        .collect();
    inner_apks.sort();
    info.split_apks = inner_apks.clone();

    // 1. 解析 APKM 的 info.json 或 XAPK 的 manifest.json
    if let Some(json_bytes) = read_zip_entry(zip, "info.json", 4 << 20)
        .or_else(|| read_zip_entry(zip, "manifest.json", 4 << 20))
    {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&json_bytes) {
            if let Some(name) = val
                .get("app_name")
                .or_else(|| val.get("name"))
                .and_then(|v| v.as_str())
            {
                info.app_name = Some(name.to_string());
            }
            if let Some(pkg) = val
                .get("pname")
                .or_else(|| val.get("package_name"))
                .and_then(|v| v.as_str())
            {
                info.package_id = Some(pkg.to_string());
            }
            if let Some(vn) = val
                .get("release_version")
                .or_else(|| val.get("version_name"))
                .and_then(|v| v.as_str())
            {
                info.version_name = Some(vn.to_string());
            }
            if let Some(vc) = val.get("versioncode").or_else(|| val.get("version_code")) {
                if let Some(s) = vc.as_str() {
                    info.version_code = Some(s.to_string());
                } else if let Some(n) = vc.as_i64() {
                    info.version_code = Some(n.to_string());
                }
            }
            if let Some(min_api) = val
                .get("min_api")
                .or_else(|| val.get("min_sdk_version"))
                .and_then(|v| {
                    v.as_str()
                        .map(|s| s.to_string())
                        .or_else(|| v.as_i64().map(|n| n.to_string()))
                })
            {
                info.min_os = Some(format_android_sdk(&min_api));
            }
            if let Some(arches) = val.get("arches").and_then(|v| v.as_array()) {
                for a in arches {
                    if let Some(s) = a.as_str() {
                        if !info.architectures.iter().any(|x| x == s) {
                            info.architectures.push(s.to_string());
                        }
                    }
                }
            }
        }
    }

    // 2. XAPK / APKM 顶层图标
    for icon_name in ["icon.png", "icon.webp"] {
        if let Some(bytes) = read_zip_entry(zip, icon_name, 4 << 20) {
            if is_supported_raster(&bytes) {
                info.icon_png_bytes = Some(bytes);
                break;
            }
        }
    }

    // 3. 解析内层主 base.apk
    let primary_apk = inner_apks
        .iter()
        .find(|n| {
            let lower = n.to_ascii_lowercase();
            lower == "base.apk" || lower.ends_with("/base.apk")
        })
        .or_else(|| {
            inner_apks
                .iter()
                .find(|n| !n.to_ascii_lowercase().contains("split_config"))
        })
        .or_else(|| inner_apks.first())
        .cloned();

    if let Some(apk_name) = primary_apk {
        if let Some(apk_bytes) = read_zip_entry(zip, &apk_name, MAX_EMBEDDED_APK_BYTES) {
            let sig_block = read_signing_block(&mut Cursor::new(&apk_bytes));
            if let Ok(mut inner_zip) = ZipArchive::new(Cursor::new(&apk_bytes)) {
                let mut inner_info = PackageInfo::new(
                    PackageKind::Apk,
                    apk_name.clone(),
                    apk_name,
                    apk_bytes.len() as u64,
                );
                inspect_apk(&mut inner_zip, sig_block.as_deref(), &mut inner_info);
                merge_inner_apk_info(info, inner_info);
            }
        } else {
            info.extra_fields.push(KeyValue {
                key: "Primary APK".to_string(),
                value: format!("{apk_name} (exceeds in-memory preview limit)"),
            });
        }
    }

    // 扫描架构分包 split_config.arm64_v8a.apk 中的 .so 原生库（如果主包无 native_libs）
    for name in &inner_apks {
        let lower = name.to_ascii_lowercase();
        for abi in ["arm64_v8a", "armeabi_v7a", "x86_64", "x86"] {
            if lower.contains(abi) {
                let normalized = abi.replace('_', "-");
                if !info.architectures.iter().any(|x| x == &normalized) {
                    info.architectures.push(normalized);
                }
            }
        }
    }
}

fn merge_inner_apk_info(dst: &mut PackageInfo, src: PackageInfo) {
    if dst.app_name.is_none() {
        dst.app_name = src.app_name;
    }
    if dst.package_id.is_none() {
        dst.package_id = src.package_id;
    }
    if dst.version_name.is_none() {
        dst.version_name = src.version_name;
    }
    if dst.version_code.is_none() {
        dst.version_code = src.version_code;
    }
    if dst.min_os.is_none() {
        dst.min_os = src.min_os;
    }
    if dst.target_os.is_none() {
        dst.target_os = src.target_os;
    }
    if dst.compile_sdk.is_none() {
        dst.compile_sdk = src.compile_sdk;
    }
    if dst.icon_png_bytes.is_none() {
        dst.icon_png_bytes = src.icon_png_bytes;
    }
    for abi in src.architectures {
        if !dst.architectures.iter().any(|x| x == &abi) {
            dst.architectures.push(abi);
        }
    }
    for tag in src.tech_tags {
        dst.push_tech_tag(tag);
    }
    for (k, v) in src.rule_details {
        dst.rule_details.entry(k).or_insert(v);
    }
    if dst.rules_version.is_none() {
        dst.rules_version = src.rules_version;
    }
    for r in src.detected_rules {
        if let Some(id) = r.rule_id.as_deref() {
            if let Some(detail) = dst.rule_details.get(id).cloned() {
                dst.push_rule_detail(detail, &r.source);
                continue;
            }
        }
        dst.push_detected_rule(&r.name, &r.category, &r.source);
    }
    if dst.supported_locales.is_empty() {
        dst.supported_locales = src.supported_locales;
    }
    dst.native_libs = src.native_libs;
    dst.permissions = src.permissions;
    dst.features_required = src.features_required;
    dst.features_optional = src.features_optional;
    dst.launch_activity = src.launch_activity;
    dst.activities_count = src.activities_count;
    dst.services_count = src.services_count;
    dst.receivers_count = src.receivers_count;
    dst.providers_count = src.providers_count;
    dst.components = src.components;
    dst.dex_count = src.dex_count;
    dst.agp_version = src.agp_version;
    dst.page_16kb_summary = src.page_16kb_summary;
    dst.debuggable = src.debuggable;
    dst.allow_backup = src.allow_backup;
    dst.uses_cleartext_traffic = src.uses_cleartext_traffic;
    dst.extract_native_libs = src.extract_native_libs;
    dst.signature_schemes = src.signature_schemes;
    dst.certificates = src.certificates;
    dst.warnings.extend(src.warnings);
}

/// 扫描并深度分析所有 Android 原生库 (.so)：ELF 架构 + 16KB 页对齐 + ZIP 偏移对齐 + SDK/加固识别
fn analyze_android_native_libs<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    prefix: &str,
    info: &mut PackageInfo,
) {
    analyze_android_native_libs_at(zip, entries, &format!("{prefix}lib/"), info);
}

/// 按任意原生库根目录（APK/AAB 为 `lib/`，AAR 为 `jni/`）扫描 `.so`
pub(crate) fn analyze_android_native_libs_at<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    lib_prefix: &str,
    info: &mut PackageInfo,
) {
    let lib_prefix = lib_prefix.to_string();
    let mut abis = BTreeSet::new();
    let mut libs = Vec::new();
    let mut total_64bit = 0usize;
    let mut aligned_16kb = 0usize;

    for e in entries {
        let Some(rest) = e.strip_prefix(&lib_prefix) else {
            continue;
        };
        let mut parts = rest.splitn(2, '/');
        let Some(abi) = parts.next().filter(|s| !s.is_empty()) else {
            continue;
        };
        let Some(so_name) = parts.next().filter(|s| s.ends_with(".so")) else {
            continue;
        };

        abis.insert(abi.to_string());

        // 读取该 .so 的 ZIP 元信息及前 16 KB ELF 头（防止读整包耗内存）
        let (size, compression, data_offset, head) = match zip.by_name(e) {
            Ok(f) => {
                let sz = f.size();
                let comp = f.compression();
                let off = f.data_start();
                let mut buf = Vec::with_capacity(16 * 1024);
                let _ = f.take(16 * 1024).read_to_end(&mut buf);
                (sz, comp, off, buf)
            }
            Err(_) => continue,
        };

        let elf = inspect_elf_header(&head);
        let format_info = elf.as_ref().map(|r| r.format_summary());

        // 16 KB Page Size 对齐判断（对标 LibChecker）
        let mut page_16kb_aligned = None;
        let mut alignment_note = None;
        if let Some(ref er) = elf {
            if er.is_64bit {
                total_64bit += 1;
                let zip_ok = if compression == CompressionMethod::Stored {
                    data_offset % 16384 == 0
                } else {
                    true
                };
                let ok = er.page_16kb_aligned && zip_ok;
                page_16kb_aligned = Some(ok);
                if ok {
                    aligned_16kb += 1;
                }
                alignment_note = Some(match (compression == CompressionMethod::Stored, er.page_16kb_aligned, zip_ok) {
                    (true, true, true) => "STORED · 16KB 对齐 ✓".to_string(),
                    (true, true, false) => "ELF 16KB · ZIP 偏移未 16KB 对齐".to_string(),
                    (true, false, _) => "STORED · 仅 4KB 页对齐".to_string(),
                    (false, true, _) => "DEFLATED · ELF 16KB ✓".to_string(),
                    (false, false, _) => "DEFLATED · 仅 4KB 页对齐".to_string(),
                });
            } else {
                alignment_note = Some(if compression == CompressionMethod::Stored {
                    "STORED · 32-bit".to_string()
                } else {
                    "DEFLATED · 32-bit".to_string()
                });
            }
        }

        // 匹配离线全量 LibChecker-Rules 与内置补充规则库
        let mut rule_label = None;
        let mut rule_category = None;
        let mut rule_id = None;
        if let Some(detail) = match_android_native_lib(so_name) {
            let label = detail.label.clone();
            let cat = detail.category.clone();
            let id = info.push_rule_detail(detail, so_name);
            info.rules_version = Some(rules_version_label().to_string());
            rule_label = Some(label.clone());
            rule_category = Some(cat.clone());
            rule_id = Some(id);
            if cat == "Packer" {
                info.push_tech_tag(format!("加固: {label}"));
                info.warnings
                    .push(format!("检测到商业加固壳特征：{label} ({so_name})"));
            } else if cat == "Framework" {
                info.push_tech_tag(label);
            }
        }

        libs.push(NativeLibInfo {
            name: so_name.to_string(),
            abi: abi.to_string(),
            size,
            size_human: format_bytes(size),
            format_info,
            page_16kb_aligned,
            alignment_note,
            rule_label,
            rule_category,
            rule_id,
        });
    }

    for abi in abis {
        if !info.architectures.iter().any(|x| x == &abi) {
            info.architectures.push(abi);
        }
    }

    // 架构位宽特性标签（Pure 64-bit / 32+64-bit / 32-bit Only）
    let has_64 = info
        .architectures
        .iter()
        .any(|a| a.contains("64") || a == "riscv64");
    let has_32 = info
        .architectures
        .iter()
        .any(|a| a == "armeabi-v7a" || a == "armeabi" || a == "x86");
    if has_64 && !has_32 {
        info.push_tech_tag("Pure 64-bit");
    } else if has_64 && has_32 {
        info.push_tech_tag("64-bit + 32-bit");
    } else if has_32 {
        info.push_tech_tag("32-bit Only");
        info.warnings
            .push("仅包含 32 位原生库，无法在纯 64 位 Android 设备上运行".to_string());
    }

    // 16 KB 页对齐全局汇总
    if total_64bit > 0 {
        if aligned_16kb == total_64bit {
            info.page_16kb_summary = Some(format!("全部兼容 ({aligned_16kb}/{total_64bit} · 16KB ✓)"));
            info.push_tech_tag("16KB Page ✓");
        } else {
            info.page_16kb_summary = Some(format!(
                "部分未对齐 ({aligned_16kb}/{total_64bit} 兼容 16KB)"
            ));
            info.push_tech_tag("非 16KB 对齐");
        }
    }

    // 按体积降序排序，优先把大核心库展示在前面
    libs.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    info.native_libs = libs;
}

/// 扫描打包结构特征（DEX 数量、AGP 版本、Kotlin、Jetpack Compose、AndroidX、Xposed 等）
fn analyze_android_archive_features<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    prefix: &str,
    info: &mut PackageInfo,
) {
    let dex_prefix = if prefix.is_empty() {
        String::new()
    } else {
        format!("{prefix}dex/")
    };
    let mut dex_count = 0usize;
    let mut has_kotlin = false;
    let mut has_compose = false;
    let mut has_androidx = false;
    let mut has_xposed = false;
    let mut has_flutter_assets = false;
    let mut has_rn_bundle = false;

    for e in entries {
        if e.starts_with(&dex_prefix) && e.ends_with(".dex") {
            let rel = &e[dex_prefix.len()..];
            if !rel.contains('/') {
                dex_count += 1;
            }
        }
        if e.starts_with("kotlin/") || e.ends_with(".kotlin_module") {
            has_kotlin = true;
        }
        if e.contains("androidx.compose.") {
            has_compose = true;
        }
        if e.starts_with("META-INF/androidx.") || e.starts_with("base/root/META-INF/androidx.") {
            has_androidx = true;
        }
        if e == "assets/xposed_init"
            || e == "META-INF/xposed/module.prop"
            || e == "base/assets/xposed_init"
        {
            has_xposed = true;
        }
        if e.contains("flutter_assets/") {
            has_flutter_assets = true;
        }
        if e.ends_with("assets/index.android.bundle") {
            has_rn_bundle = true;
        }
    }

    info.dex_count = dex_count;
    if dex_count > 1 {
        info.push_tech_tag(format!("MultiDex ({dex_count})"));
    }
    if has_kotlin {
        info.push_tech_tag("Kotlin");
    }
    if has_compose {
        info.push_tech_tag("Jetpack Compose");
        if let Some(detail) = match_well_known_feature("jetpack_compose") {
            info.push_rule_detail(detail, "META-INF/androidx.compose.*");
            info.rules_version = Some(rules_version_label().to_string());
        }
    }
    if has_androidx {
        info.push_tech_tag("AndroidX");
    }
    if has_xposed {
        info.push_tech_tag("Xposed Module");
        if let Some(detail) = match_well_known_feature("xposed") {
            info.push_rule_detail(detail, "xposed_init");
        }
    }
    if has_flutter_assets {
        info.push_tech_tag("Flutter");
        if let Some(detail) = match_well_known_feature("flutter") {
            info.push_rule_detail(detail, "flutter_assets/");
            info.rules_version = Some(rules_version_label().to_string());
        }
    }
    if has_rn_bundle {
        info.push_tech_tag("React Native");
        if let Some(detail) = match_well_known_feature("react_native") {
            info.push_rule_detail(detail, "index.android.bundle");
            info.rules_version = Some(rules_version_label().to_string());
        }
    }

    // 读取 Android Gradle Plugin 版本（app-metadata.properties）
    let agp_candidates = [
        "META-INF/com/android/build/gradle/app-metadata.properties",
        "BUNDLE-METADATA/com.android.tools.build.gradle/app-metadata.properties",
    ];
    for p in agp_candidates {
        if let Some(bytes) = read_zip_entry(zip, p, 64 * 1024) {
            let text = String::from_utf8_lossy(&bytes);
            for line in text.lines() {
                if let Some(v) = line.strip_prefix("androidGradlePluginVersion=") {
                    let ver = v.trim().to_string();
                    if !ver.is_empty() {
                        info.agp_version = Some(ver.clone());
                        info.extra_fields.push(KeyValue {
                            key: "Android Gradle Plugin".to_string(),
                            value: ver,
                        });
                        break;
                    }
                }
            }
            if info.agp_version.is_some() {
                break;
            }
        }
    }
}

fn extract_manifest_from_axml(
    events: &[AxmlEvent],
    info: &mut PackageInfo,
    label_ref: &mut Option<u32>,
    icon_refs: &mut Vec<u32>,
    min_sdk: &mut Option<String>,
    target_sdk: &mut Option<String>,
    compile_sdk: &mut Option<String>,
) {
    let mut perms = BTreeSet::new();
    let mut req_features = BTreeSet::new();
    let mut opt_features = BTreeSet::new();

    let mut current_activity: Option<String> = None;
    let mut in_intent_filter = false;
    let mut has_main = false;
    let mut has_launcher = false;

    for ev in events {
        match ev {
            AxmlEvent::StartElement { name, attrs } => match name.as_str() {
                "manifest" => {
                    if let Some(pkg) = attrs.get("package") {
                        info.package_id = Some(pkg.clone());
                    }
                    if let Some(vn) = attrs.get("versionName") {
                        if !vn.starts_with('@') {
                            info.version_name = Some(vn.clone());
                        }
                    }
                    if let Some(vc) = attrs.get("versionCode") {
                        info.version_code = Some(vc.clone());
                    }
                    if let Some(cs) = attrs.get("compileSdkVersion") {
                        *compile_sdk = Some(cs.clone());
                    }
                }
                "uses-sdk" => {
                    if let Some(v) = attrs.get("minSdkVersion") {
                        *min_sdk = Some(v.clone());
                    }
                    if let Some(v) = attrs.get("targetSdkVersion") {
                        *target_sdk = Some(v.clone());
                    }
                }
                "uses-permission" | "uses-permission-sdk-23" => {
                    if let Some(p) = attrs.get("name") {
                        perms.insert(p.clone());
                    }
                }
                "uses-feature" => {
                    let feat = attrs
                        .get("name")
                        .cloned()
                        .or_else(|| attrs.get("glEsVersion").map(|g| format!("OpenGL ES {g}")));
                    if let Some(f) = feat {
                        let required = attrs.get("required").map(|s| s != "false").unwrap_or(true);
                        if required {
                            req_features.insert(f);
                        } else {
                            opt_features.insert(f);
                        }
                    }
                }
                "application" => {
                    if let Some(lbl) = attrs.get("label") {
                        if let Some(id) = parse_res_id(lbl) {
                            *label_ref = Some(id);
                        } else if !lbl.is_empty() {
                            info.app_name = Some(lbl.clone());
                        }
                    }
                    for key in ["icon", "roundIcon"] {
                        if let Some(ic) = attrs.get(key) {
                            if let Some(id) = parse_res_id(ic) {
                                icon_refs.push(id);
                            }
                        }
                    }
                    if let Some(dbg) = attrs.get("debuggable") {
                        let is_dbg = dbg == "true";
                        info.debuggable = Some(is_dbg);
                        if is_dbg {
                            info.warnings
                                .push("android:debuggable=\"true\"（此 APK 为调试构建）".to_string());
                        }
                    }
                    if let Some(ab) = attrs.get("allowBackup") {
                        info.allow_backup = Some(ab == "true");
                    }
                    if let Some(ct) = attrs.get("usesCleartextTraffic") {
                        let allow = ct == "true";
                        info.uses_cleartext_traffic = Some(allow);
                        if allow {
                            info.warnings.push(
                                "android:usesCleartextTraffic=\"true\"（允许明文 HTTP 流量）"
                                    .to_string(),
                            );
                        }
                    }
                    if let Some(en) = attrs.get("extractNativeLibs") {
                        info.extract_native_libs = Some(en == "true");
                    }
                }
                "meta-data" => {
                    if let Some(mname) = attrs.get("name") {
                        if mname == "xposedmodule" {
                            info.push_tech_tag("Xposed Module");
                        }
                    }
                }
                "activity" | "activity-alias" => {
                    info.activities_count += 1;
                    let cname = attrs.get("name").cloned();
                    current_activity = cname.clone();
                    if let Some(n) = cname {
                        record_component(info, "activity", &n, attrs.get("exported"));
                    }
                }
                "service" => {
                    info.services_count += 1;
                    if let Some(n) = attrs.get("name") {
                        record_component(info, "service", n, attrs.get("exported"));
                    }
                }
                "receiver" => {
                    info.receivers_count += 1;
                    if let Some(n) = attrs.get("name") {
                        record_component(info, "receiver", n, attrs.get("exported"));
                    }
                }
                "provider" => {
                    info.providers_count += 1;
                    if let Some(n) = attrs.get("name") {
                        record_component(info, "provider", n, attrs.get("exported"));
                    }
                }
                "intent-filter" if current_activity.is_some() => {
                    in_intent_filter = true;
                    has_main = false;
                    has_launcher = false;
                }
                "action" if in_intent_filter => {
                    if attrs.get("name").map(|s| s.as_str()) == Some("android.intent.action.MAIN") {
                        has_main = true;
                    }
                }
                "category" if in_intent_filter => {
                    if attrs.get("name").map(|s| s.as_str())
                        == Some("android.intent.category.LAUNCHER")
                    {
                        has_launcher = true;
                    }
                }
                _ => {}
            },
            AxmlEvent::EndElement { name } => match name.as_str() {
                "intent-filter" => {
                    if in_intent_filter && has_main && has_launcher && info.launch_activity.is_none()
                    {
                        info.launch_activity = current_activity.clone();
                    }
                    in_intent_filter = false;
                }
                "activity" | "activity-alias" => {
                    current_activity = None;
                }
                _ => {}
            },
        }
    }

    info.permissions = perms.into_iter().collect();
    info.features_required = req_features.into_iter().collect();
    info.features_optional = opt_features.into_iter().collect();
}

fn record_component(
    info: &mut PackageInfo,
    kind: &str,
    class_name: &str,
    exported_attr: Option<&String>,
) {
    let exported = exported_attr.map(|v| v == "true");
    // 兼容 AndroidManifest 中以 "." 开头的相对类名
    let fqcn = if class_name.starts_with('.') {
        if let Some(pkg) = info.package_id.as_deref() {
            format!("{pkg}{class_name}")
        } else {
            class_name.to_string()
        }
    } else {
        class_name.to_string()
    };

    let mut rule_label = None;
    let mut rule_id = None;
    if let Some(detail) = match_android_component(kind, &fqcn) {
        let label = detail.label.clone();
        let id = info.push_rule_detail(detail, &fqcn);
        info.rules_version = Some(rules_version_label().to_string());
        rule_label = Some(label);
        rule_id = Some(id);
    }
    // 防止超大型应用几千个组件撑爆预览 JSON，保留前 300 个代表性组件（优先保留带规则/exported 组件）
    if info.components.len() < 300 || rule_label.is_some() || exported == Some(true) {
        info.components.push(ComponentInfo {
            name: class_name.to_string(),
            kind: kind.to_string(),
            exported,
            rule_label,
            rule_id,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn extract_manifest_from_proto(
    elem: &ProtoXmlElement,
    info: &mut PackageInfo,
    label_ref_id: &mut Option<u32>,
    label_ref_name: &mut Option<(String, String)>,
    icon_ref_id: &mut Option<u32>,
    icon_ref_name: &mut Option<(String, String)>,
    min_sdk: &mut Option<String>,
    target_sdk: &mut Option<String>,
    compile_sdk: &mut Option<String>,
) {
    let mut perms = BTreeSet::new();
    let mut req_features = BTreeSet::new();
    let mut opt_features = BTreeSet::new();

    fn walk(
        el: &ProtoXmlElement,
        info: &mut PackageInfo,
        label_ref_id: &mut Option<u32>,
        label_ref_name: &mut Option<(String, String)>,
        icon_ref_id: &mut Option<u32>,
        icon_ref_name: &mut Option<(String, String)>,
        min_sdk: &mut Option<String>,
        target_sdk: &mut Option<String>,
        compile_sdk: &mut Option<String>,
        perms: &mut BTreeSet<String>,
        req_features: &mut BTreeSet<String>,
        opt_features: &mut BTreeSet<String>,
    ) {
        match el.name.as_str() {
            "manifest" => {
                if let Some(pkg) = el.attrs.get("package") {
                    info.package_id = Some(pkg.clone());
                }
                if let Some(vn) = el.attrs.get("versionName") {
                    info.version_name = Some(vn.clone());
                }
                if let Some(vc) = el.attrs.get("versionCode") {
                    info.version_code = Some(vc.clone());
                }
                if let Some(cs) = el.attrs.get("compileSdkVersion") {
                    *compile_sdk = Some(cs.clone());
                }
            }
            "uses-sdk" => {
                if let Some(v) = el.attrs.get("minSdkVersion") {
                    *min_sdk = Some(v.clone());
                }
                if let Some(v) = el.attrs.get("targetSdkVersion") {
                    *target_sdk = Some(v.clone());
                }
            }
            "uses-permission" | "uses-permission-sdk-23" => {
                if let Some(p) = el.attrs.get("name") {
                    perms.insert(p.clone());
                }
            }
            "uses-feature" => {
                let feat = el
                    .attrs
                    .get("name")
                    .cloned()
                    .or_else(|| el.attrs.get("glEsVersion").map(|g| format!("OpenGL ES {g}")));
                if let Some(f) = feat {
                    let required = el.attrs.get("required").map(|s| s != "false").unwrap_or(true);
                    if required {
                        req_features.insert(f);
                    } else {
                        opt_features.insert(f);
                    }
                }
            }
            "application" => {
                if let Some(lbl) = el.attrs.get("label") {
                    if let Some(id) = parse_res_id(lbl) {
                        *label_ref_id = Some(id);
                    } else if let Some(pair) = parse_res_name(lbl) {
                        *label_ref_name = Some(pair);
                    } else if !lbl.is_empty() {
                        info.app_name = Some(lbl.clone());
                    }
                }
                if let Some(ic) = el.attrs.get("icon").or_else(|| el.attrs.get("roundIcon")) {
                    if let Some(id) = parse_res_id(ic) {
                        *icon_ref_id = Some(id);
                    } else if let Some(pair) = parse_res_name(ic) {
                        *icon_ref_name = Some(pair);
                    }
                }
                if let Some(dbg) = el.attrs.get("debuggable") {
                    let is_dbg = dbg == "true";
                    info.debuggable = Some(is_dbg);
                    if is_dbg {
                        info.warnings
                            .push("android:debuggable=\"true\"（此 AAB 为调试构建）".to_string());
                    }
                }
                if let Some(ab) = el.attrs.get("allowBackup") {
                    info.allow_backup = Some(ab == "true");
                }
                if let Some(ct) = el.attrs.get("usesCleartextTraffic") {
                    info.uses_cleartext_traffic = Some(ct == "true");
                }
            }
            "activity" | "activity-alias" => {
                info.activities_count += 1;
                if let Some(n) = el.attrs.get("name") {
                    record_component(info, "activity", n, el.attrs.get("exported"));
                }
                if info.launch_activity.is_none() {
                    let is_launcher = el.children.iter().any(|c| {
                        c.name == "intent-filter"
                            && c.children.iter().any(|a| {
                                a.name == "action"
                                    && a.attrs.get("name").map(|s| s.as_str())
                                        == Some("android.intent.action.MAIN")
                            })
                            && c.children.iter().any(|cat| {
                                cat.name == "category"
                                    && cat.attrs.get("name").map(|s| s.as_str())
                                        == Some("android.intent.category.LAUNCHER")
                            })
                    });
                    if is_launcher {
                        info.launch_activity = el.attrs.get("name").cloned();
                    }
                }
            }
            "service" => {
                info.services_count += 1;
                if let Some(n) = el.attrs.get("name") {
                    record_component(info, "service", n, el.attrs.get("exported"));
                }
            }
            "receiver" => {
                info.receivers_count += 1;
                if let Some(n) = el.attrs.get("name") {
                    record_component(info, "receiver", n, el.attrs.get("exported"));
                }
            }
            "provider" => {
                info.providers_count += 1;
                if let Some(n) = el.attrs.get("name") {
                    record_component(info, "provider", n, el.attrs.get("exported"));
                }
            }
            _ => {}
        }

        for child in &el.children {
            walk(
                child,
                info,
                label_ref_id,
                label_ref_name,
                icon_ref_id,
                icon_ref_name,
                min_sdk,
                target_sdk,
                compile_sdk,
                perms,
                req_features,
                opt_features,
            );
        }
    }

    walk(
        elem,
        info,
        label_ref_id,
        label_ref_name,
        icon_ref_id,
        icon_ref_name,
        min_sdk,
        target_sdk,
        compile_sdk,
        &mut perms,
        &mut req_features,
        &mut opt_features,
    );

    info.permissions = perms.into_iter().collect();
    info.features_required = req_features.into_iter().collect();
    info.features_optional = opt_features.into_iter().collect();
}

fn apply_android_sdks(
    info: &mut PackageInfo,
    min_sdk: Option<String>,
    target_sdk: Option<String>,
    compile_sdk: Option<String>,
) {
    if let Some(s) = min_sdk {
        info.min_os = Some(format_android_sdk(&s));
    }
    if let Some(s) = target_sdk {
        info.target_os = Some(format_android_sdk(&s));
    }
    if let Some(s) = compile_sdk {
        info.compile_sdk = Some(format_android_sdk(&s));
    }
}

fn pick_best_arsc_string(arsc: &[u8], id: u32) -> Option<String> {
    let vals = lookup_resource_values(arsc, id);
    vals.into_iter()
        .filter_map(|v| Some((v.language, v.string?)))
        .min_by_key(|(lang, _)| match *lang {
            [0, 0] => 0,
            [b'z', b'h'] => 1,
            [b'e', b'n'] => 2,
            _ => 3,
        })
        .map(|(_, s)| s)
}

fn resolve_arsc_color(arsc: &[u8], raw: &str, depth: u8) -> Option<u32> {
    if depth > 3 {
        return None;
    }
    if let Some(hex) = raw.trim().strip_prefix('#') {
        return parse_hex_color(hex);
    }
    let id = parse_res_id(raw)?;
    for v in lookup_resource_values(arsc, id) {
        if (0x1c..=0x1f).contains(&v.value_type) {
            return Some(v.value_data);
        }
        if v.value_type == 0x01 || v.value_type == 0x07 {
            if let Some(c) = resolve_arsc_color(arsc, &format!("@0x{:08x}", v.value_data), depth + 1)
            {
                return Some(c);
            }
        }
    }
    None
}

fn resolve_arsc_layer<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    arsc: &[u8],
    raw: &str,
    depth: u8,
) -> Option<IconLayer> {
    if depth > 3 {
        return None;
    }
    if let Some(hex) = raw.trim().strip_prefix('#') {
        return parse_hex_color(hex).map(IconLayer::Color);
    }
    let id = parse_res_id(raw)?;
    let vals = lookup_resource_values(arsc, id);

    // 优先尝试纯色资源值
    if let Some(v) = vals.iter().find(|v| (0x1c..=0x1f).contains(&v.value_type)) {
        return Some(IconLayer::Color(v.value_data));
    }

    let mut files: Vec<(u16, String)> = vals
        .iter()
        .filter_map(|v| Some((v.density, v.string.clone()?)))
        .filter(|(_, p)| p.starts_with("res/"))
        .collect();
    files.sort_by_key(|(density, path)| {
        let is_xml = path.ends_with(".xml");
        let eff_density = if *density >= 0xFFFE { 0 } else { *density };
        (is_xml, std::cmp::Reverse(eff_density))
    });

    for (_, path) in files {
        let Some(bytes) = read_zip_entry(zip, &path, 8 << 20) else {
            continue;
        };
        if is_supported_raster(&bytes) {
            return Some(IconLayer::Raster(bytes));
        }
        if path.ends_with(".xml") {
            if let Some(events) = parse_axml(&bytes) {
                if let Some(tree) = tree_from_axml(&events) {
                    let color_cb = |s: &str| resolve_arsc_color(arsc, s, 0);
                    if let Some(svg) = vector_xml_to_svg(&tree, &color_cb) {
                        return Some(IconLayer::Svg(svg));
                    }
                    if let Some(inner_ref) = find_attr_in_tree(&tree, "drawable") {
                        if let Some(layer) = resolve_arsc_layer(zip, arsc, &inner_ref, depth + 1) {
                            return Some(layer);
                        }
                    }
                }
            }
        }
    }

    for v in vals {
        if v.value_type == 0x01 || v.value_type == 0x07 {
            if let Some(layer) =
                resolve_arsc_layer(zip, arsc, &format!("@0x{:08x}", v.value_data), depth + 1)
            {
                return Some(layer);
            }
        }
    }
    None
}

fn resolve_arsc_icon<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    arsc: &[u8],
    id: u32,
    depth: u8,
) -> Option<(Vec<u8>, Option<String>)> {
    if depth > 2 {
        return None;
    }
    let mut files: Vec<(u16, String)> = lookup_resource_values(arsc, id)
        .into_iter()
        .filter_map(|v| Some((v.density, v.string?)))
        .filter(|(_, p)| p.starts_with("res/"))
        .collect();

    files.sort_by_key(|(density, path)| {
        let is_xml = path.ends_with(".xml");
        let eff_density = if *density >= 0xFFFE { 0 } else { *density };
        (is_xml, std::cmp::Reverse(eff_density))
    });

    for (_, path) in files {
        let Some(bytes) = read_zip_entry(zip, &path, 8 << 20) else {
            continue;
        };
        if is_supported_raster(&bytes) {
            return Some((bytes, None));
        }
        if path.ends_with(".xml") {
            if let Some(events) = parse_axml(&bytes) {
                if let Some(tree) = tree_from_axml(&events) {
                    if tree.name == "adaptive-icon" {
                        let bg_ref = find_child_drawable(&tree, "background");
                        let fg_ref = find_child_drawable(&tree, "foreground");
                        let bg = bg_ref
                            .as_deref()
                            .and_then(|r| resolve_arsc_layer(zip, arsc, r, depth + 1));
                        let fg = fg_ref
                            .as_deref()
                            .and_then(|r| resolve_arsc_layer(zip, arsc, r, depth + 1));
                        if let Some(res) = composite_adaptive_icon(bg, fg) {
                            return Some(res);
                        }
                    }
                    let color_cb = |s: &str| resolve_arsc_color(arsc, s, 0);
                    if let Some(svg) = vector_xml_to_svg(&tree, &color_cb) {
                        if let Some(png) = rasterize_svg_to_png(&svg, 256) {
                            return Some((png, Some(svg)));
                        }
                    }
                }
            }
        }
    }
    None
}

fn resolve_proto_color(pb_res: &[u8], raw: &str, depth: u8) -> Option<u32> {
    if depth > 3 {
        return None;
    }
    if let Some(hex) = raw.trim().strip_prefix('#') {
        return parse_hex_color(hex);
    }
    let tid = parse_res_id(raw);
    let tname = parse_res_name(raw);
    let pair = tname.as_ref().map(|(t, n)| (t.as_str(), n.as_str()));
    if tid.is_none() && pair.is_none() {
        return None;
    }
    for v in lookup_proto_resources(pb_res, tid, pair) {
        if let Some(c) = v.color {
            return Some(c);
        }
        if let Some(rid) = v.ref_id {
            if let Some(c) = resolve_proto_color(pb_res, &format!("@0x{rid:08x}"), depth + 1) {
                return Some(c);
            }
        }
        if let Some(rname) = &v.ref_name {
            if let Some(c) = resolve_proto_color(pb_res, &format!("@{rname}"), depth + 1) {
                return Some(c);
            }
        }
    }
    None
}

fn resolve_aab_layer<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    pb_res: &[u8],
    raw: &str,
    depth: u8,
) -> Option<IconLayer> {
    if depth > 3 {
        return None;
    }
    if let Some(hex) = raw.trim().strip_prefix('#') {
        return parse_hex_color(hex).map(IconLayer::Color);
    }
    let tid = parse_res_id(raw);
    let tname = parse_res_name(raw);
    let pair = tname.as_ref().map(|(t, n)| (t.as_str(), n.as_str()));
    if tid.is_none() && pair.is_none() {
        return None;
    }

    let mut vals = lookup_proto_resources(pb_res, tid, pair);
    if let Some(c) = vals.iter().find_map(|v| v.color) {
        return Some(IconLayer::Color(c));
    }

    vals.sort_by_key(|v| {
        let is_xml = v.file_path.as_deref().map_or(true, |p| p.ends_with(".xml"));
        let eff_density = if v.density >= 0xFFFE { 0 } else { v.density };
        (is_xml, std::cmp::Reverse(eff_density))
    });

    for v in &vals {
        if let Some(rel) = &v.file_path {
            let full = if rel.starts_with("base/") {
                rel.clone()
            } else {
                format!("base/{rel}")
            };
            if let Some(bytes) = read_zip_entry(zip, &full, 8 << 20) {
                if is_supported_raster(&bytes) {
                    return Some(IconLayer::Raster(bytes));
                }
                if full.ends_with(".xml") {
                    if let Some(root) = parse_proto_xml_node(&bytes) {
                        let tree = tree_from_proto(&root);
                        let color_cb = |s: &str| resolve_proto_color(pb_res, s, 0);
                        if let Some(svg) = vector_xml_to_svg(&tree, &color_cb) {
                            return Some(IconLayer::Svg(svg));
                        }
                        if let Some(inner_ref) = find_attr_in_tree(&tree, "drawable") {
                            if let Some(layer) =
                                resolve_aab_layer(zip, pb_res, &inner_ref, depth + 1)
                            {
                                return Some(layer);
                            }
                        }
                    }
                }
            }
        }
        if let Some(rid) = v.ref_id {
            if let Some(layer) =
                resolve_aab_layer(zip, pb_res, &format!("@0x{rid:08x}"), depth + 1)
            {
                return Some(layer);
            }
        }
        if let Some(rn) = &v.ref_name {
            if let Some(layer) = resolve_aab_layer(zip, pb_res, &format!("@{rn}"), depth + 1) {
                return Some(layer);
            }
        }
    }
    None
}

/// 递归解析 AAB 图标资源（优先高密度 PNG/WebP；支持 Adaptive Icon 前景+背景合成与纯 Vector XML 光栅化）
fn resolve_aab_icon<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    pb_res: &[u8],
    target_id: Option<u32>,
    target_name: Option<(&str, &str)>,
    depth: u8,
) -> Option<(Vec<u8>, Option<String>)> {
    if depth > 3 {
        return None;
    }
    let mut vals = lookup_proto_resources(pb_res, target_id, target_name);
    vals.sort_by_key(|v| {
        let is_xml = v
            .file_path
            .as_deref()
            .map_or(true, |p| p.ends_with(".xml"));
        let eff_density = if v.density >= 0xFFFE { 0 } else { v.density };
        (is_xml, std::cmp::Reverse(eff_density))
    });

    for v in &vals {
        if let Some(rel) = &v.file_path {
            let full = if rel.starts_with("base/") {
                rel.clone()
            } else {
                format!("base/{rel}")
            };
            if let Some(bytes) = read_zip_entry(zip, &full, 8 << 20) {
                if is_supported_raster(&bytes) {
                    return Some((bytes, None));
                }
                if full.ends_with(".xml") {
                    if let Some(root) = parse_proto_xml_node(&bytes) {
                        let tree = tree_from_proto(&root);
                        if tree.name == "adaptive-icon" {
                            let bg_ref = find_child_drawable(&tree, "background");
                            let fg_ref = find_child_drawable(&tree, "foreground");
                            let bg = bg_ref
                                .as_deref()
                                .and_then(|r| resolve_aab_layer(zip, pb_res, r, depth + 1));
                            let fg = fg_ref
                                .as_deref()
                                .and_then(|r| resolve_aab_layer(zip, pb_res, r, depth + 1));
                            if let Some(res) = composite_adaptive_icon(bg, fg) {
                                return Some(res);
                            }
                        }
                        let color_cb = |s: &str| resolve_proto_color(pb_res, s, 0);
                        if let Some(svg) = vector_xml_to_svg(&tree, &color_cb) {
                            if let Some(png) = rasterize_svg_to_png(&svg, 256) {
                                return Some((png, Some(svg)));
                            }
                        }
                    }
                }
            }
        }
        if v.ref_id.is_some() || v.ref_name.is_some() {
            let ref_pair = v
                .ref_name
                .as_deref()
                .and_then(|s| s.split_once('/'));
            if let Some(icon) = resolve_aab_icon(zip, pb_res, v.ref_id, ref_pair, depth + 1) {
                return Some(icon);
            }
        }
    }
    None
}

fn find_child_drawable(root: &VecXmlNode, child_tag: &str) -> Option<String> {
    for c in &root.children {
        if c.name == child_tag {
            if let Some(d) = c.attrs.get("drawable") {
                return Some(d.clone());
            }
        }
        if let Some(found) = find_child_drawable(c, child_tag) {
            return Some(found);
        }
    }
    None
}

fn find_attr_in_tree(node: &VecXmlNode, attr: &str) -> Option<String> {
    if let Some(v) = node.attrs.get(attr) {
        return Some(v.clone());
    }
    for c in &node.children {
        if let Some(v) = find_attr_in_tree(c, attr) {
            return Some(v);
        }
    }
    None
}

fn fallback_android_icon<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    prefix: &str,
) -> Option<Vec<u8>> {
    let res_prefix = format!("{prefix}res/");
    let density_rank = |n: &str| {
        ["xxxhdpi", "xxhdpi", "xhdpi", "hdpi", "mdpi"]
            .iter()
            .position(|d| n.contains(d))
            .unwrap_or(9)
    };

    // 第一轮：优先匹配标准启动图标命名（兼容 ic_launcher / launcher_icon / app_icon / ic_app）
    let candidate = entries
        .iter()
        .filter(|n| {
            let lower = n.to_ascii_lowercase();
            lower.starts_with(&res_prefix)
                && (lower.ends_with(".png") || lower.ends_with(".webp"))
                && (lower.contains("ic_launcher")
                    || lower.contains("launcher_icon")
                    || lower.contains("app_icon")
                    || lower.contains("ic_app"))
                && !lower.contains("foreground")
                && !lower.contains("background")
                && !lower.contains("monochrome")
        })
        .min_by_key(|n| (density_rank(n), n.contains("round")))
        .cloned()
        // 第二轮：兜底匹配任何 mipmap-* 目录中的高密度图标（兼容自定义文件名与前景位图）
        .or_else(|| {
            entries
                .iter()
                .filter(|n| {
                    let lower = n.to_ascii_lowercase();
                    lower.starts_with(&res_prefix)
                        && lower.contains("mipmap")
                        && (lower.ends_with(".png") || lower.ends_with(".webp"))
                        && !lower.contains("background")
                        && !lower.contains("monochrome")
                })
                .min_by_key(|n| (density_rank(n), n.contains("foreground"), n.contains("round")))
                .cloned()
        })
        // 第三轮：针对仅提供 Vector Adaptive Icon 的 AAB/APK，兜底匹配 drawable 下的品牌 Logo 位图
        .or_else(|| {
            entries
                .iter()
                .filter(|n| {
                    let lower = n.to_ascii_lowercase();
                    lower.starts_with(&res_prefix)
                        && lower.contains("drawable")
                        && (lower.ends_with(".png") || lower.ends_with(".webp"))
                        && (lower.contains("logo")
                            || lower.contains("app_icon")
                            || lower.contains("ic_launcher"))
                        && !lower.contains("background")
                        && !lower.contains("monochrome")
                        && !lower.contains("notification")
                        && !lower.contains("ic_stat")
                        && !lower.contains("banner")
                })
                .min_by_key(|n| (density_rank(n), n.len()))
                .cloned()
        })?;

    let bytes = read_zip_entry(zip, &candidate, 8 << 20)?;
    is_supported_raster(&bytes).then_some(bytes)
}

fn detect_apk_signatures<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    entries: &[String],
    sig_block: Option<&[u8]>,
    info: &mut PackageInfo,
) {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut has_v1 = false;
    for name in entries {
        let upper = name.to_ascii_uppercase();
        if upper.starts_with("META-INF/")
            && (upper.ends_with(".RSA") || upper.ends_with(".DSA") || upper.ends_with(".EC"))
        {
            has_v1 = true;
            if let Some(bytes) = read_zip_entry(zip, name, 2 << 20) {
                for mut cert in extract_pkcs7_certificates(&bytes) {
                    if seen.insert(cert.sha256.clone().unwrap_or_default()) {
                        cert.scheme = Some("v1".to_string());
                        info.certificates.push(cert);
                    }
                }
            }
        }
    }
    if has_v1 {
        info.signature_schemes.push("v1 (JAR)".to_string());
    }

    // v2 / v3 / v3.1：直接解析 APK Signing Block 取得方案与证书（无 v1 时也能得到指纹）
    if let Some(block) = sig_block {
        let parsed = parse_signing_block(block);
        for scheme in &parsed.schemes {
            let s = scheme.to_string();
            if !info.signature_schemes.contains(&s) {
                info.signature_schemes.push(s);
            }
        }
        for (scheme, der) in parsed.certs {
            if let Some(mut cert) = parse_der_certificate(&der) {
                if seen.insert(cert.sha256.clone().unwrap_or_default()) {
                    cert.scheme = Some(scheme.to_string());
                    info.certificates.push(cert);
                }
            }
        }
    }
}

/// 精确读取 APK Signing Block 原始字节（通过 EOCD 定位，不受文件尾部窗口限制）
pub fn read_apk_signing_block(path: &Path) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    read_signing_block(&mut f)
}

fn parse_res_id(s: &str) -> Option<u32> {
    let hex = s.strip_prefix("@0x").or_else(|| s.strip_prefix("0x"))?;
    u32::from_str_radix(hex, 16).ok()
}

fn parse_res_name(s: &str) -> Option<(String, String)> {
    let rest = s.strip_prefix('@')?;
    let (ty, name) = rest.split_once('/')?;
    if !ty.is_empty() && !name.is_empty() {
        Some((ty.to_string(), name.to_string()))
    } else {
        None
    }
}

/// 将 Android API Level 映射为易读的 Android 系统版本名
pub fn format_android_sdk(sdk: &str) -> String {
    let Ok(api) = sdk.trim().parse::<u32>() else {
        return format!("API {sdk}");
    };
    let name = match api {
        19 => Some("4.4 KitKat"),
        21 => Some("5.0 Lollipop"),
        22 => Some("5.1 Lollipop"),
        23 => Some("6.0 Marshmallow"),
        24 => Some("7.0 Nougat"),
        25 => Some("7.1 Nougat"),
        26 => Some("8.0 Oreo"),
        27 => Some("8.1 Oreo"),
        28 => Some("9 Pie"),
        29 => Some("10"),
        30 => Some("11"),
        31 => Some("12"),
        32 => Some("12L"),
        33 => Some("13"),
        34 => Some("14"),
        35 => Some("15"),
        36 => Some("16"),
        37 => Some("17"),
        _ => None,
    };
    match name {
        Some(ver) => format!("Android {ver} (API {api})"),
        None => format!("API {api}"),
    }
}
