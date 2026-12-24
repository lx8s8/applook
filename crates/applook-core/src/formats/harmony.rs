//! HarmonyOS Ability Package (`.hap` / `.hap.1`) 解析器
//! 同时支持 Stage 模型 (`module.json`) 与 FA 模型 (`config.json`)。

use std::collections::BTreeSet;
use std::io::{Cursor, Read, Seek};

use serde_json::Value;
use zip::ZipArchive;

use super::android_elf::inspect_elf_header;
use super::rules::{match_android_native_lib, rules_version_label};
use super::harmony_index::lookup_string;
use super::{read_zip_entry, zip_entry_names, MAX_EMBEDDED_APK_BYTES};
use crate::icon::is_supported_raster;
use crate::model::{format_bytes, KeyValue, NativeLibInfo, PackageInfo};

/// 解析 HarmonyOS `.hap` 应用包
pub fn inspect_hap<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);

    if let Some(bytes) = read_zip_entry(zip, "module.json", 4 << 20) {
        if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
            parse_stage_module_json(&val, info);
            resolve_hap_labels(zip, &val, info);
        }
    } else if let Some(bytes) = read_zip_entry(zip, "config.json", 4 << 20) {
        if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
            parse_fa_config_json(&val, info);
        }
    } else {
        info.warnings
            .push("HAP 包内未找到 module.json 或 config.json".to_string());
    }

    // 扫描 libs/<abi>/*.so 原生库并解析 ELF 架构信息
    let mut abis = BTreeSet::new();
    for e in &entries {
        if let Some(rest) = e.strip_prefix("libs/") {
            let parts: Vec<&str> = rest.split('/').collect();
            if parts.len() >= 2 && !parts[0].is_empty() {
                let abi = parts[0];
                abis.insert(abi.to_string());
                if rest.ends_with(".so") {
                    let lib_name = parts.last().copied().unwrap_or(rest);
                    let mut size = 0u64;
                    let mut elf_fmt = None;
                    let mut align_note = None;
                    if let Ok(mut f) = zip.by_name(e) {
                        size = f.size();
                        align_note = Some(format!("{:?}", f.compression()));
                        let mut head = vec![0u8; (size as usize).min(16 * 1024)];
                        if f.read_exact(&mut head).is_ok() {
                            if let Some(elf) = inspect_elf_header(&head) {
                                elf_fmt = Some(elf.format_summary());
                            }
                        }
                    }
                    let mut rule_label = None;
                    let mut rule_category = None;
                    let mut rule_id = None;
                    if let Some(detail) = match_android_native_lib(lib_name) {
                        let label = detail.label.clone();
                        let cat = detail.category.clone();
                        let id = info.push_rule_detail(detail, e);
                        info.rules_version = Some(rules_version_label().to_string());
                        rule_label = Some(label);
                        rule_category = Some(cat);
                        rule_id = Some(id);
                    }
                    info.native_libs.push(NativeLibInfo {
                        name: lib_name.to_string(),
                        abi: abi.to_string(),
                        size,
                        size_human: format_bytes(size),
                        format_info: elf_fmt,
                        page_16kb_aligned: None,
                        alignment_note: align_note,
                        rule_label,
                        rule_category,
                        rule_id,
                    });
                }
            }
        }
    }
    info.architectures = abis.into_iter().collect();
    info.native_libs
        .sort_by(|a, b| a.abi.cmp(&b.abi).then_with(|| b.size.cmp(&a.size)));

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


/// 通过 `resources.index` 把 `app.labelId` / `module.descriptionId` 解析为真实应用名与简介
fn resolve_hap_labels<R: Read + Seek>(zip: &mut ZipArchive<R>, val: &Value, info: &mut PackageInfo) {
    let Some(index) = read_zip_entry(zip, "resources.index", 16 << 20) else {
        return;
    };
    let id_of = |ptr: &str| val.pointer(ptr).and_then(|v| v.as_u64()).map(|v| v as u32);

    if let Some(name) = id_of("/app/labelId").and_then(|id| lookup_string(&index, id)) {
        if let Some(module_name) = info.app_name.take() {
            if module_name != name {
                info.extra_fields.push(KeyValue {
                    key: "Module".to_string(),
                    value: module_name,
                });
            }
        }
        info.app_name = Some(name);
    }
    if info.description.is_none() {
        info.description = id_of("/module/descriptionId").and_then(|id| lookup_string(&index, id));
    }
}

/// 解析 HarmonyOS 整包 `.app`（内含 `pack.info` 与多个 `.hap` / `.hsp`）
pub fn inspect_harmony_app<R: Read + Seek>(zip: &mut ZipArchive<R>, info: &mut PackageInfo) {
    let entries = zip_entry_names(zip);

    let mut modules: Vec<String> = entries
        .iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.ends_with(".hap") || l.ends_with(".hsp")
        })
        .cloned()
        .collect();
    modules.sort();

    // 优先解析 entry 主模块，其次第一个 .hap
    let primary = modules
        .iter()
        .find(|n| n.to_ascii_lowercase().contains("entry") && n.to_ascii_lowercase().ends_with(".hap"))
        .or_else(|| modules.iter().find(|n| n.to_ascii_lowercase().ends_with(".hap")))
        .cloned();

    if let Some(name) = primary {
        if let Some(bytes) = read_zip_entry(zip, &name, MAX_EMBEDDED_APK_BYTES) {
            if let Ok(mut inner) = ZipArchive::new(Cursor::new(bytes)) {
                inspect_hap(&mut inner, info);
            }
        }
    }

    // pack.info 兜底包名 / 版本 / 发布者
    if let Some(bytes) = read_zip_entry(zip, "pack.info", 4 << 20) {
        if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
            let s = |ptr: &str| val.pointer(ptr).and_then(|v| v.as_str()).map(str::to_string);
            if info.package_id.is_none() {
                info.package_id = s("/summary/app/bundleName");
            }
            if info.version_name.is_none() {
                info.version_name = s("/summary/app/version/name");
            }
            if info.version_code.is_none() {
                info.version_code = val
                    .pointer("/summary/app/version/code")
                    .and_then(|v| v.as_i64())
                    .map(|n| n.to_string());
            }
        }
    }

    info.split_modules = modules;
}
