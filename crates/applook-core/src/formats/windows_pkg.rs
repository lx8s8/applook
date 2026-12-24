//! Windows 应用包与 NuGet 包解析器：
//! 支持 .msix / .appx / .msixbundle / .appxbundle / .nupkg / .snupkg

use std::collections::BTreeSet;
use std::io::{Read, Seek};

use roxmltree::Document;
use zip::ZipArchive;

use super::{read_zip_entry, zip_entry_names};
use crate::icon::is_supported_raster;
use crate::model::{KeyValue, PackageInfo};

/// 解析 MSIX / APPX 包
pub fn inspect_msix<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);
    let Some(xml_bytes) = read_zip_entry(zip, "AppxManifest.xml", 4 << 20) else {
        info.warnings.push("包内未找到 AppxManifest.xml".to_string());
        return;
    };
    let xml_str = strip_utf8_bom(&xml_bytes);
    let Ok(doc) = Document::parse(xml_str) else {
        info.warnings.push("AppxManifest.xml XML 解析失败".to_string());
        return;
    };

    let mut logo_path: Option<String> = None;

    for node in doc.descendants().filter(|n| n.is_element()) {
        match node.tag_name().name() {
            "Identity" => {
                info.package_id = node.attribute("Name").map(|s| s.to_string());
                info.version_name = node.attribute("Version").map(|s| s.to_string());
                if let Some(arch) = node.attribute("ProcessorArchitecture") {
                    info.architectures.push(arch.to_string());
                }
                if info.publisher.is_none() {
                    info.publisher = node.attribute("Publisher").map(|s| s.to_string());
                }
            }
            "DisplayName" => {
                if let Some(text) = node.text() {
                    let t = text.trim();
                    if !t.is_empty() && !t.starts_with("ms-resource:") {
                        info.app_name = Some(t.to_string());
                    }
                }
            }
            "PublisherDisplayName" => {
                if let Some(text) = node.text() {
                    let t = text.trim();
                    if !t.is_empty() && !t.starts_with("ms-resource:") {
                        info.publisher = Some(t.to_string());
                    }
                }
            }
            "Description" => {
                if let Some(text) = node.text() {
                    let t = text.trim();
                    if !t.is_empty() && !t.starts_with("ms-resource:") {
                        info.description = Some(t.to_string());
                    }
                }
            }
            "Logo" => {
                if let Some(text) = node.text() {
                    let t = text.trim().replace('\\', "/");
                    if !t.is_empty() {
                        logo_path = Some(t);
                    }
                }
            }
            "TargetDeviceFamily" => {
                if let Some(min) = node.attribute("MinVersion") {
                    info.min_os = Some(format!("Windows {min}"));
                }
                if let Some(max) = node.attribute("MaxVersionTested") {
                    info.target_os = Some(format!("Windows {max}"));
                }
                if let Some(name) = node.attribute("Name") {
                    info.device_families.push(name.to_string());
                }
            }
            "Capability" | "DeviceCapability" => {
                if let Some(cap) = node.attribute("Name") {
                    info.permissions.push(cap.to_string());
                }
            }
            _ => {}
        }
    }

    // 匹配精确 Logo 或带 scale-200 / scale-150 后缀的高清 Logo
    if let Some(logo) = logo_path {
        let stem = logo.trim_end_matches(".png").to_ascii_lowercase();
        let best = entries
            .iter()
            .filter(|e| {
                let l = e.to_ascii_lowercase();
                l == logo.to_ascii_lowercase() || (l.starts_with(&stem) && l.ends_with(".png"))
            })
            .max_by_key(|e| {
                if e.contains("scale-400") {
                    4
                } else if e.contains("scale-200") {
                    3
                } else if e.contains("scale-150") {
                    2
                } else {
                    1
                }
            })
            .cloned();
        if let Some(p) = best {
            if let Some(bytes) = read_zip_entry(zip, &p, 8 << 20) {
                if is_supported_raster(&bytes) {
                    info.icon_png_bytes = Some(bytes);
                }
            }
        }
    }
}

/// 解析 MSIXBUNDLE / APPXBUNDLE 多架构包集合
pub fn inspect_msix_bundle<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let Some(xml_bytes) = read_zip_entry(zip, "AppxMetadata/AppxBundleManifest.xml", 4 << 20) else {
        info.warnings
            .push("包内未找到 AppxMetadata/AppxBundleManifest.xml".to_string());
        return;
    };
    let xml_str = strip_utf8_bom(&xml_bytes);
    let Ok(doc) = Document::parse(xml_str) else {
        return;
    };

    let mut arches = BTreeSet::new();
    for node in doc.descendants().filter(|n| n.is_element()) {
        match node.tag_name().name() {
            "Identity" => {
                info.package_id = node.attribute("Name").map(|s| s.to_string());
                info.version_name = node.attribute("Version").map(|s| s.to_string());
                info.publisher = node.attribute("Publisher").map(|s| s.to_string());
            }
            "Package" => {
                if let Some(arch) = node.attribute("Architecture") {
                    arches.insert(arch.to_string());
                }
                if let Some(file_name) = node.attribute("FileName") {
                    info.split_apks.push(file_name.to_string());
                }
            }
            _ => {}
        }
    }
    info.architectures = arches.into_iter().collect();
}

/// 解析 NuGet (`.nupkg` / `.snupkg`)
pub fn inspect_nupkg<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);
    let Some(nuspec_name) = entries
        .iter()
        .find(|n| n.to_ascii_lowercase().ends_with(".nuspec") && !n.contains('/'))
        .cloned()
    else {
        info.warnings.push("包内未找到 .nuspec 清单".to_string());
        return;
    };

    let Some(xml_bytes) = read_zip_entry(zip, &nuspec_name, 4 << 20) else {
        return;
    };
    let xml_str = strip_utf8_bom(&xml_bytes);
    let Ok(doc) = Document::parse(xml_str) else {
        return;
    };

    let mut icon_rel: Option<String> = None;
    for node in doc.descendants().filter(|n| n.is_element()) {
        let text = node.text().map(|s| s.trim()).unwrap_or("");
        if text.is_empty() {
            continue;
        }
        match node.tag_name().name() {
            "id" => info.package_id = Some(text.to_string()),
            "title" => info.app_name = Some(text.to_string()),
            "version" => info.version_name = Some(text.to_string()),
            "authors" => info.publisher = Some(text.to_string()),
            "description" => info.description = Some(text.to_string()),
            "license" => info.extra_fields.push(KeyValue {
                key: "License".to_string(),
                value: text.to_string(),
            }),
            "projectUrl" => info.extra_fields.push(KeyValue {
                key: "Project URL".to_string(),
                value: text.to_string(),
            }),
            "icon" => icon_rel = Some(text.replace('\\', "/")),
            _ => {}
        }
    }

    if info.app_name.is_none() {
        info.app_name = info.package_id.clone();
    }
    if let Some(icon_path) = icon_rel {
        if let Some(bytes) = read_zip_entry(zip, &icon_path, 4 << 20) {
            if is_supported_raster(&bytes) {
                info.icon_png_bytes = Some(bytes);
            }
        }
    }
}

fn strip_utf8_bom(bytes: &[u8]) -> &str {
    let slice = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    std::str::from_utf8(slice).unwrap_or("")
}
