//! Windows 应用包与 NuGet 包解析器：
//! 支持 .msix / .appx / .msixbundle / .appxbundle / .nupkg / .snupkg

use std::collections::BTreeSet;
use std::io::{Cursor, Read, Seek};

use roxmltree::Document;
use zip::ZipArchive;

use super::{read_zip_entry, zip_entry_names, MAX_EMBEDDED_APK_BYTES};
use crate::icon::is_supported_raster;
use crate::model::{KeyValue, PackageInfo, PackageKind};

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
    let mut app_packages: Vec<String> = Vec::new();
    let mut resource_packages: Vec<String> = Vec::new();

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
                    let pkg_type = node.attribute("Type").unwrap_or("");
                    if pkg_type.eq_ignore_ascii_case("resource") {
                        resource_packages.push(file_name.to_string());
                    } else {
                        app_packages.push(file_name.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    info.architectures = arches.into_iter().collect();

    // 深入主应用子包（.msix / .appx）补齐应用名、描述、系统要求、权限与图标
    let mut logo_hint: Option<String> = None;
    for app_pkg in &app_packages {
        let Some(pkg_bytes) = read_zip_entry(zip, app_pkg, MAX_EMBEDDED_APK_BYTES) else {
            continue;
        };
        let Ok(mut inner_zip) = ZipArchive::new(Cursor::new(pkg_bytes)) else {
            continue;
        };
        // 记录清单里的 Logo 相对路径供后续资源包（如 scale-400）精准匹配
        if logo_hint.is_none() {
            if let Some(m_bytes) = read_zip_entry(&mut inner_zip, "AppxManifest.xml", 4 << 20) {
                if let Ok(m_doc) = Document::parse(strip_utf8_bom(&m_bytes)) {
                    for n in m_doc.descendants().filter(|n| n.is_element()) {
                        if n.tag_name().name() == "Logo" {
                            if let Some(t) = n.text().map(str::trim).filter(|s| !s.is_empty()) {
                                logo_hint = Some(t.replace('\\', "/"));
                                break;
                            }
                        }
                    }
                }
            }
        }
        let mut sub = PackageInfo::new(PackageKind::Msix, app_pkg.clone(), app_pkg.clone(), 0);
        inspect_msix(&mut inner_zip, &mut sub);

        if info.app_name.is_none() {
            info.app_name = sub.app_name;
        }
        if let Some(pub_name) = sub.publisher {
            // 优先使用可读的 PublisherDisplayName 覆盖 CN= 证书 DN
            if info.publisher.as_deref().is_none_or(|p| p.contains("CN=")) {
                info.publisher = Some(pub_name);
            }
        }
        if info.description.is_none() {
            info.description = sub.description;
        }
        if info.min_os.is_none() {
            info.min_os = sub.min_os;
        }
        if info.target_os.is_none() {
            info.target_os = sub.target_os;
        }
        if info.device_families.is_empty() {
            info.device_families = sub.device_families;
        }
        if info.permissions.is_empty() {
            info.permissions = sub.permissions;
        }
        if info.icon_png_bytes.is_none() {
            info.icon_png_bytes = sub.icon_png_bytes;
        }
        break;
    }

    // 优先检查高分资源子包（例如 scale-400.msix / scale-200.msix），替换或补全高清图标
    resource_packages.sort_by_key(|name| {
        let lower = name.to_ascii_lowercase();
        if lower.contains("scale-400") {
            0
        } else if lower.contains("scale-200") {
            1
        } else if lower.contains("scale-150") {
            2
        } else if lower.contains("scale-125") {
            3
        } else {
            4
        }
    });
    for res_pkg in resource_packages.iter().take(2) {
        let lower = res_pkg.to_ascii_lowercase();
        if info.icon_png_bytes.is_some() && !lower.contains("scale-") {
            continue;
        }
        let Some(pkg_bytes) = read_zip_entry(zip, res_pkg, MAX_EMBEDDED_APK_BYTES) else {
            continue;
        };
        let Ok(mut res_zip) = ZipArchive::new(Cursor::new(pkg_bytes)) else {
            continue;
        };
        if let Some(icon) = find_logo_in_zip(&mut res_zip, logo_hint.as_deref()) {
            info.icon_png_bytes = Some(icon);
            break;
        }
    }
}

/// 在 MSIX/APPX 资源包中按 Logo 路径或常见应用图标命名提取最高清 PNG
fn find_logo_in_zip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    logo_hint: Option<&str>,
) -> Option<Vec<u8>> {
    let entries = zip_entry_names(zip);
    let score = |e: &str| {
        let l = e.to_ascii_lowercase();
        let scale = if l.contains("scale-400") || l.contains("targetsize-256") {
            40
        } else if l.contains("scale-200") || l.contains("targetsize-96") {
            30
        } else if l.contains("scale-150") || l.contains("targetsize-64") {
            20
        } else {
            10
        };
        let prefer = if l.contains("storelogo") || l.contains("square150x150") || l.contains("square44x44") {
            5
        } else {
            0
        };
        let penalty = if l.contains("contrast-") || l.contains("unplated") {
            0
        } else {
            2
        };
        scale + prefer + penalty
    };

    let candidate = if let Some(logo) = logo_hint {
        let stem = logo.trim_end_matches(".png").to_ascii_lowercase();
        entries
            .iter()
            .filter(|e| {
                let l = e.to_ascii_lowercase();
                l == logo.to_ascii_lowercase() || (l.starts_with(&stem) && l.ends_with(".png"))
            })
            .max_by_key(|e| score(e))
            .cloned()
    } else {
        None
    }
    .or_else(|| {
        entries
            .iter()
            .filter(|e| {
                let l = e.to_ascii_lowercase();
                l.ends_with(".png")
                    && (l.contains("storelogo")
                        || l.contains("square150x150logo")
                        || l.contains("square44x44logo")
                        || l.contains("logo"))
                    && !l.contains("splash")
                    && !l.contains("wide310")
            })
            .max_by_key(|e| score(e))
            .cloned()
    })?;

    let bytes = read_zip_entry(zip, &candidate, 8 << 20)?;
    is_supported_raster(&bytes).then_some(bytes)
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
