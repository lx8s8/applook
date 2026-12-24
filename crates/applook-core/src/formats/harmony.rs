//! HarmonyOS Ability Package (`.hap` / `.hap.1`) 解析器
//! 同时支持 Stage 模型 (`module.json`) 与 FA 模型 (`config.json`)。

use std::collections::BTreeSet;
use std::io::{Read, Seek};

use serde_json::Value;
use zip::ZipArchive;

use super::{read_zip_entry, zip_entry_names};
use crate::icon::is_supported_raster;
use crate::model::{KeyValue, PackageInfo};

/// 解析 HarmonyOS `.hap` 应用包
pub fn inspect_hap<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);

    if let Some(bytes) = read_zip_entry(zip, "module.json", 4 << 20) {
        if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
            parse_stage_module_json(&val, info);
        }
    } else if let Some(bytes) = read_zip_entry(zip, "config.json", 4 << 20) {
        if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
            parse_fa_config_json(&val, info);
        }
    } else {
        info.warnings
            .push("HAP 包内未找到 module.json 或 config.json".to_string());
    }

    // 扫描 libs/ 下的原生 ABI
    let mut abis = BTreeSet::new();
    for e in &entries {
        if let Some(rest) = e.strip_prefix("libs/") {
            if let Some(abi) = rest.split('/').next() {
                if !abi.is_empty() {
                    abis.insert(abi.to_string());
                }
            }
        }
    }
    info.architectures = abis.into_iter().collect();

    // 兜底查找包内图标文件
    let icon_cand = entries
        .iter()
        .find(|n| {
            let l = n.to_ascii_lowercase();
            (l.ends_with(".png") || l.ends_with(".webp"))
                && (l.contains("app_icon") || l.contains("icon."))
        })
        .cloned();
    if let Some(path) = icon_cand {
        if let Some(bytes) = read_zip_entry(zip, &path, 8 << 20) {
            if is_supported_raster(&bytes) {
                info.icon_png_bytes = Some(bytes);
            }
        }
    }
}

fn parse_stage_module_json(val: &Value, info: &mut PackageInfo) {
    if let Some(app) = val.get("app") {
        info.package_id = app
            .get("bundleName")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        info.version_name = app
            .get("versionName")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        info.version_code = app
            .get("versionCode")
            .and_then(|v| v.as_i64())
            .map(|n| n.to_string());
        info.publisher = app
            .get("vendor")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        if let Some(api) = app.get("minAPIVersion").and_then(|v| v.as_i64()) {
            info.min_os = Some(format!("HarmonyOS API {api}"));
        }
        if let Some(api) = app.get("targetAPIVersion").and_then(|v| v.as_i64()) {
            info.target_os = Some(format!("HarmonyOS API {api}"));
        }
        if let Some(dbg) = app.get("debug").and_then(|v| v.as_bool()) {
            info.debuggable = Some(dbg);
        }
    }

    if let Some(module) = val.get("module") {
        if let Some(name) = module.get("name").and_then(|v| v.as_str()) {
            info.app_name = Some(name.to_string());
        }
        if let Some(mtype) = module.get("type").and_then(|v| v.as_str()) {
            info.extra_fields.push(KeyValue {
                key: "Module Type".to_string(),
                value: mtype.to_string(),
            });
        }
        if let Some(devs) = module.get("deviceTypes").and_then(|v| v.as_array()) {
            for d in devs {
                if let Some(s) = d.as_str() {
                    info.device_families.push(s.to_string());
                }
            }
        }
        if let Some(perms) = module.get("requestPermissions").and_then(|v| v.as_array()) {
            for p in perms {
                if let Some(name) = p.get("name").and_then(|v| v.as_str()) {
                    info.permissions.push(name.to_string());
                }
            }
        }
    }
}

fn parse_fa_config_json(val: &Value, info: &mut PackageInfo) {
    if let Some(app) = val.get("app") {
        info.package_id = app
            .get("bundleName")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        info.publisher = app
            .get("vendor")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        if let Some(ver) = app.get("version") {
            info.version_name = ver
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            info.version_code = ver
                .get("code")
                .and_then(|v| v.as_i64())
                .map(|n| n.to_string());
        }
        if let Some(api) = app.get("apiVersion") {
            if let Some(min) = api.get("compatible").and_then(|v| v.as_i64()) {
                info.min_os = Some(format!("HarmonyOS API {min}"));
            }
            if let Some(target) = api.get("target").and_then(|v| v.as_i64()) {
                info.target_os = Some(format!("HarmonyOS API {target}"));
            }
        }
    }
    if let Some(module) = val.get("module") {
        if let Some(name) = module.get("name").and_then(|v| v.as_str()) {
            info.app_name = Some(name.to_string());
        }
        if let Some(devs) = module.get("deviceType").and_then(|v| v.as_array()) {
            for d in devs {
                if let Some(s) = d.as_str() {
                    info.device_families.push(s.to_string());
                }
            }
        }
        if let Some(perms) = module.get("reqPermissions").and_then(|v| v.as_array()) {
            for p in perms {
                if let Some(name) = p.get("name").and_then(|v| v.as_str()) {
                    info.permissions.push(name.to_string());
                }
            }
        }
    }
}
