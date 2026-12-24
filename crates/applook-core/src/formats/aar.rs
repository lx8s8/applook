//! Android Library Archive (`.aar`) 解析器
//! 解析明文/二进制 `AndroidManifest.xml`、`jni/<abi>/*.so`（复用 ELF 16KB 对齐与 LibChecker 规则）、
//! `classes.jar` 类数量与语言特性、`proguard.txt` 混淆规则、`R.txt` 资源符号及 `prefab/` C++ 预编译库。

use std::collections::BTreeSet;
use std::io::{Cursor, Read, Seek};

use roxmltree::Document;
use zip::ZipArchive;

use super::android::analyze_android_native_libs_at;
use super::android_axml::{parse_axml, AxmlEvent};
use super::rules::{match_android_component, rules_version_label};
use super::{read_zip_entry, zip_entry_names, MAX_RESOURCE_BYTES};
use crate::model::{ComponentInfo, KeyValue, PackageInfo};

const ANDROID_NS: &str = "http://schemas.android.com/apk/res/android";

/// 解析 Android `.aar` 依赖库归档
pub fn inspect_aar<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);

    // 1. 解析 AndroidManifest.xml（AAR 中通常为明文 XML，兼容二进制 AXML）
    if let Some(bytes) = read_zip_entry(zip, "AndroidManifest.xml", 8 << 20) {
        if bytes.starts_with(&[0x03, 0x00, 0x08, 0x00]) {
            if let Some(events) = parse_axml(&bytes) {
                for ev in events {
                    if let AxmlEvent::StartElement { name, attrs } = ev {
                        match name.as_str() {
                            "manifest" => {
                                info.package_id = attrs.get("package").cloned();
                                info.version_name = attrs.get("versionName").cloned();
                                info.version_code = attrs.get("versionCode").cloned();
                            }
                            "uses-sdk" => {
                                if let Some(min) = attrs.get("minSdkVersion") {
                                    info.min_os = Some(format!("Android API {min}"));
                                }
                                if let Some(target) = attrs.get("targetSdkVersion") {
                                    info.target_os = Some(format!("Android API {target}"));
                                }
                            }
                            "uses-permission" | "uses-permission-sdk-23" => {
                                if let Some(p) = attrs.get("name") {
                                    if !info.permissions.contains(p) {
                                        info.permissions.push(p.clone());
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        } else if let Ok(text) = std::str::from_utf8(&bytes) {
            parse_plain_manifest(text, info);
        }
    } else {
        info.warnings
            .push("AAR 中未找到 AndroidManifest.xml".to_string());
    }

    // 2. 扫描 jni/<abi>/*.so 原生库（含 16KB 页对齐与 LibChecker 规则）
    analyze_android_native_libs_at(zip, &entries, "jni/", info);

    // 3. 检查 classes.jar 及 libs/*.jar
    let jar_names: Vec<String> = entries
        .iter()
        .filter(|e| e.ends_with(".jar"))
        .cloned()
        .collect();
    let mut total_classes = 0usize;
    let mut has_kotlin = false;
    let mut has_compose = false;
    let mut top_packages = BTreeSet::new();

    for jar_name in &jar_names {
        if let Some(jar_bytes) = read_zip_entry(zip, jar_name, MAX_RESOURCE_BYTES) {
            if let Ok(jar_zip) = ZipArchive::new(Cursor::new(jar_bytes)) {
                for name in jar_zip.file_names() {
                    if name.ends_with(".class") {
                        total_classes += 1;
                        if let Some(dir) = name.rsplit_once('/').map(|(d, _)| d) {
                            let pkg = dir.replace('/', ".");
                            let prefix: String = pkg.split('.').take(3).collect::<Vec<_>>().join(".");
                            if !prefix.is_empty() {
                                top_packages.insert(prefix);
                            }
                        }
                    }
                    if name.ends_with(".kotlin_module") || name.contains("kotlin/") {
                        has_kotlin = true;
                    }
                    if name.contains("androidx/compose/") {
                        has_compose = true;
                    }
                }
            }
        }
    }

    if total_classes > 0 {
        info.extra_fields.push(KeyValue {
            key: "Java/Kotlin Classes".to_string(),
            value: format!("{total_classes} ({} JAR)", jar_names.len()),
        });
    }
    if has_kotlin {
        info.push_tech_tag("Kotlin");
    }
    if has_compose {
        info.push_tech_tag("Jetpack Compose");
    }
    if !top_packages.is_empty() {
        let preview: Vec<String> = top_packages.into_iter().take(6).collect();
        info.extra_fields.push(KeyValue {
            key: "Packages".to_string(),
            value: preview.join(", "),
        });
    }

    // 4. ProGuard / R8 消费端混淆规则
    for rule_file in ["proguard.txt", "consumer-rules.pro"] {
        if let Some(bytes) = read_zip_entry(zip, rule_file, 2 << 20) {
            let text = String::from_utf8_lossy(&bytes);
            let rule_lines: Vec<&str> = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .collect();
            if !rule_lines.is_empty() {
                info.push_tech_tag("ProGuard Rules");
                info.extra_fields.push(KeyValue {
                    key: format!("ProGuard ({rule_file})"),
                    value: format!("{} 条有效规则", rule_lines.len()),
                });
            }
        }
    }

    // 5. R.txt 资源符号表统计
    if let Some(bytes) = read_zip_entry(zip, "R.txt", 8 << 20) {
        let count = bytes.iter().filter(|&&b| b == b'\n').count();
        if count > 0 {
            info.extra_fields.push(KeyValue {
                key: "R.txt Symbols".to_string(),
                value: format!("{count}"),
            });
        }
    }

    // 6. Prefab (C/C++ 原生头文件与导出模块)
    let prefab_modules: BTreeSet<String> = entries
        .iter()
        .filter_map(|e| e.strip_prefix("prefab/modules/"))
        .filter_map(|r| r.split('/').next())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    if !prefab_modules.is_empty() {
        info.push_tech_tag("Prefab C/C++");
        info.extra_fields.push(KeyValue {
            key: "Prefab Modules".to_string(),
            value: prefab_modules.into_iter().collect::<Vec<_>>().join(", "),
        });
    }

    // 若未解析出应用显示名，取 package_id 最后一段或文件名
    if info.app_name.is_none() {
        info.app_name = info
            .package_id
            .as_deref()
            .and_then(|p| p.rsplit('.').next())
            .filter(|s| !s.is_empty())
            .map(str::to_string);
    }
}

fn parse_plain_manifest(xml: &str, info: &mut PackageInfo) {
    let Ok(doc) = Document::parse(xml) else {
        return;
    };
    let root = doc.root_element();
    if let Some(pkg) = root.attribute("package") {
        info.package_id = Some(pkg.to_string());
    }
    if let Some(vn) = root.attribute((ANDROID_NS, "versionName")) {
        info.version_name = Some(vn.to_string());
    }
    if let Some(vc) = root.attribute((ANDROID_NS, "versionCode")) {
        info.version_code = Some(vc.to_string());
    }

    let mut perms = BTreeSet::new();
    for node in root.descendants().filter(|n| n.is_element()) {
        match node.tag_name().name() {
            "uses-sdk" => {
                if let Some(min) = node.attribute((ANDROID_NS, "minSdkVersion")) {
                    info.min_os = Some(format!("Android API {min}"));
                }
                if let Some(target) = node.attribute((ANDROID_NS, "targetSdkVersion")) {
                    info.target_os = Some(format!("Android API {target}"));
                }
            }
            "uses-permission" | "uses-permission-sdk-23" => {
                if let Some(name) = node.attribute((ANDROID_NS, "name")) {
                    perms.insert(name.to_string());
                }
            }
            "application" => {
                if let Some(label) = node.attribute((ANDROID_NS, "label")) {
                    if !label.starts_with('@') && !label.is_empty() {
                        info.app_name = Some(label.to_string());
                    }
                }
            }
            tag @ ("activity" | "activity-alias" | "service" | "receiver" | "provider") => {
                if let Some(raw_name) = node.attribute((ANDROID_NS, "name")) {
                    let full_name = resolve_comp_name(raw_name, info.package_id.as_deref());
                    let kind = if tag == "activity-alias" { "activity" } else { tag };
                    match kind {
                        "activity" => info.activities_count += 1,
                        "service" => info.services_count += 1,
                        "receiver" => info.receivers_count += 1,
                        "provider" => info.providers_count += 1,
                        _ => {}
                    }
                    let exported = node
                        .attribute((ANDROID_NS, "exported"))
                        .map(|v| v.eq_ignore_ascii_case("true"));
                    let mut rule_label = None;
                    let mut rule_id = None;
                    if let Some(detail) = match_android_component(kind, &full_name) {
                        let label = detail.label.clone();
                        let id = info.push_rule_detail(detail, &full_name);
                        info.rules_version = Some(rules_version_label().to_string());
                        rule_label = Some(label);
                        rule_id = Some(id);
                    }
                    info.components.push(ComponentInfo {
                        name: full_name,
                        kind: kind.to_string(),
                        exported,
                        rule_label,
                        rule_id,
                    });
                }
            }
            _ => {}
        }
    }
    info.permissions = perms.into_iter().collect();
}

fn resolve_comp_name(name: &str, pkg: Option<&str>) -> String {
    if let Some(p) = pkg {
        if name.starts_with('.') {
            return format!("{p}{name}");
        }
        if !name.contains('.') {
            return format!("{p}.{name}");
        }
    }
    name.to_string()
}
