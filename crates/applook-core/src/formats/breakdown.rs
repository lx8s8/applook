//! 包体积构成统计：按压缩后占用把 ZIP 条目归类为 DEX / 原生库 / 资源 / Assets 等分段

use std::collections::BTreeMap;
use std::io::{Read, Seek};

use zip::ZipArchive;

use crate::model::{format_bytes, PackageKind, SizeSegment};

/// 嵌套分包内存读取上限（超过则按整包归类为 Split APKs / Sub Packages）
const MAX_NESTED_BYTES: u64 = 96 << 20;

type Acc = BTreeMap<&'static str, (&'static str, u64)>;

/// 计算体积构成（返回按占用降序的分段；无有效条目时返回空）
pub fn compute_size_breakdown<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    kind: PackageKind,
) -> Vec<SizeSegment> {
    let mut acc: Acc = BTreeMap::new();
    let mut total: u64 = 0;
    accumulate(zip, kind, &mut acc, &mut total, 0);

    if total == 0 {
        return Vec::new();
    }

    let mut segs: Vec<SizeSegment> = acc
        .into_iter()
        .filter(|(_, (_, bytes))| *bytes > 0)
        .map(|(key, (label, bytes))| SizeSegment {
            key: key.to_string(),
            label: label.to_string(),
            bytes,
            bytes_human: format_bytes(bytes),
            percent: (bytes as f64 * 100.0 / total as f64) as f32,
        })
        .collect();
    segs.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    segs
}

fn accumulate<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    kind: PackageKind,
    acc: &mut Acc,
    total: &mut u64,
    depth: u8,
) {
    // 先收集条目元信息，避免遍历期间重复借用 zip
    let mut nested: Vec<(String, PackageKind)> = Vec::new();
    for i in 0..zip.len() {
        let Ok(entry) = zip.by_index_raw(i) else {
            continue;
        };
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        let lower = name.to_ascii_lowercase();
        let csize = entry.compressed_size();

        // 分包容器内的内嵌 .apk / .msix / .appx / .hap / .hsp：递归按真实内容归类
        let nested_kind = if lower.ends_with(".apk") {
            Some(PackageKind::Apk)
        } else if lower.ends_with(".msix") || lower.ends_with(".appx") {
            Some(PackageKind::Msix)
        } else if lower.ends_with(".hap") || lower.ends_with(".hsp") {
            Some(PackageKind::Hap)
        } else {
            None
        };
        if let Some(nk) = nested_kind {
            if depth == 0 && entry.size() <= MAX_NESTED_BYTES {
                nested.push((name, nk));
                continue;
            }
        }

        let (key, label) = classify(kind, &name);
        let slot = acc.entry(key).or_insert((label, 0));
        slot.1 = slot.1.saturating_add(csize);
        *total = total.saturating_add(csize);
    }

    for (name, nk) in nested {
        let Ok(mut f) = zip.by_name(&name) else {
            continue;
        };
        let mut buf = Vec::with_capacity(f.size() as usize);
        if f.read_to_end(&mut buf).is_err() {
            continue;
        }
        drop(f);
        match ZipArchive::new(std::io::Cursor::new(buf)) {
            Ok(mut inner) => accumulate(&mut inner, nk, acc, total, depth + 1),
            Err(_) => {
                let slot = acc.entry("splits").or_insert(("Split Packages", 0));
                slot.1 = slot.1.saturating_add(0);
            }
        }
    }
}

fn classify(kind: PackageKind, name: &str) -> (&'static str, &'static str) {
    let lower = name.to_ascii_lowercase();
    match kind {
        PackageKind::Apk
        | PackageKind::Aab
        | PackageKind::Apkm
        | PackageKind::Apks
        | PackageKind::Xapk => classify_android(&lower),
        PackageKind::Aar => classify_aar(&lower),
        PackageKind::Ipa | PackageKind::Tipa | PackageKind::XcArchive | PackageKind::AppEx => {
            classify_apple(name, &lower)
        }
        PackageKind::Hap | PackageKind::Hsp | PackageKind::HarmonyApp => classify_harmony(&lower),
        _ => classify_windows(&lower),
    }
}

fn classify_android(lower: &str) -> (&'static str, &'static str) {
    if lower.ends_with(".apk") {
        return ("splits", "Split APKs");
    }
    if lower.ends_with(".dex") || lower.contains("/dex/") {
        return ("dex", "DEX");
    }
    if lower.ends_with(".so") && (lower.starts_with("lib/") || lower.contains("/lib/")) {
        return ("native", "Native Libs");
    }
    if lower == "resources.arsc" || lower.contains("resources.pb") || lower.starts_with("res/") || lower.contains("/res/") {
        return ("resources", "Resources");
    }
    if lower.starts_with("assets/") || lower.contains("/assets/") {
        return ("assets", "Assets");
    }
    if lower.contains("proguard") || lower.contains("mapping") || lower.starts_with("bundle-metadata/") {
        return ("mapping", "Metadata / Mapping");
    }
    ("other", "Other")
}

fn classify_apple(name: &str, lower: &str) -> (&'static str, &'static str) {
    // 去掉 Payload/<App>.app/ 或 Products/Applications/<App>.app/ 前缀
    let rel = match lower.find(".app/") {
        Some(idx) => &name[idx + 5..],
        None => name,
    };
    let rel_lower = rel.to_ascii_lowercase();
    if rel_lower.starts_with("frameworks/") || rel_lower.starts_with("contents/frameworks/") {
        return ("frameworks", "Frameworks");
    }
    if rel_lower.starts_with("plugins/") || rel_lower.starts_with("watch/") {
        return ("plugins", "PlugIns / Watch");
    }
    if rel_lower == "assets.car" {
        return ("assets", "Assets.car");
    }
    if rel_lower.contains(".lproj/") {
        return ("localization", "Localization");
    }
    if !rel.contains('/') && !rel.contains('.') && !rel.is_empty() {
        return ("binary", "Main Binary");
    }
    ("resources", "Resources")
}

fn classify_aar(lower: &str) -> (&'static str, &'static str) {
    if lower.ends_with(".jar") {
        return ("dex", "JAR / Bytecode");
    }
    if lower.ends_with(".so") && lower.starts_with("jni/") {
        return ("native", "Native Libs");
    }
    if lower.starts_with("res/") || lower == "r.txt" {
        return ("resources", "Resources");
    }
    if lower.starts_with("assets/") {
        return ("assets", "Assets");
    }
    ("other", "Other")
}

fn classify_harmony(lower: &str) -> (&'static str, &'static str) {
    if lower.starts_with("libs/") && lower.ends_with(".so") {
        return ("native", "Native Libs");
    }
    if lower.starts_with("ets/") || lower.ends_with(".abc") {
        return ("dex", "Code (ABC)");
    }
    if lower.starts_with("resources/") || lower == "resources.index" {
        return ("resources", "Resources");
    }
    ("other", "Other")
}

fn classify_windows(lower: &str) -> (&'static str, &'static str) {
    if lower.ends_with(".msix") || lower.ends_with(".appx") {
        return ("splits", "Sub Packages");
    }
    if lower.ends_with(".dll") || lower.ends_with(".exe") || lower.ends_with(".winmd") {
        return ("binary", "Binaries");
    }
    if lower.starts_with("assets/") || lower.contains("/assets/") {
        return ("assets", "Assets");
    }
    if lower.starts_with("lib/") || lower.starts_with("runtimes/") {
        return ("native", "Libraries");
    }
    ("other", "Other")
}
