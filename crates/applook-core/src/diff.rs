//! 双包 Diff 对比引擎（Old vs New）与 Markdown 审计报告生成器
//! 支持对比 APK/AAB/IPA/HAP/MSIX 等任意两版包的体积增量、版本/SDK 变化、签名证书一致性、
//! 权限增删（含高危标注）、第三方 SDK/框架增删、原生库增删与大小变动、Exported 组件增删

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::model::{format_bytes, PackageInfo, PermissionInfo};

/// 两包对比中的简要摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageSummary {
    pub file_name: String,
    pub badge: String,
    pub app_name: Option<String>,
    pub package_id: Option<String>,
    pub version_name: Option<String>,
    pub version_code: Option<String>,
    pub min_os: Option<String>,
    pub target_os: Option<String>,
    pub file_size: u64,
    pub file_size_human: String,
    pub cert_sha256: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_title_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_distribution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_trophy_count: Option<usize>,
}

/// 体积分段增量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentDelta {
    pub key: String,
    pub label: String,
    pub old_bytes: u64,
    pub new_bytes: u64,
    pub delta_bytes: i64,
}

/// 原生库大小变化条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeLibDelta {
    pub abi: String,
    pub name: String,
    pub old_size: u64,
    pub new_size: u64,
    pub delta_bytes: i64,
}

/// 两包结构化对比结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageDiff {
    pub old: PackageSummary,
    pub new: PackageSummary,
    pub size_delta_bytes: i64,
    pub size_delta_human: String,
    pub size_delta_percent: f32,
    pub package_id_changed: bool,
    pub signing_changed: bool,
    pub segment_deltas: Vec<SegmentDelta>,
    pub permissions_added: Vec<PermissionInfo>,
    pub permissions_removed: Vec<PermissionInfo>,
    pub rules_added: Vec<String>,
    pub rules_removed: Vec<String>,
    pub native_libs_added: Vec<NativeLibDelta>,
    pub native_libs_removed: Vec<NativeLibDelta>,
    pub native_libs_resized: Vec<NativeLibDelta>,
    pub exported_added: Vec<String>,
    pub exported_removed: Vec<String>,
}

fn summarize(info: &PackageInfo) -> PackageSummary {
    PackageSummary {
        file_name: info.file_name.clone(),
        badge: info.badge.clone(),
        app_name: info.app_name.clone(),
        package_id: info.package_id.clone(),
        version_name: info.version_name.clone(),
        version_code: info.version_code.clone(),
        min_os: info.min_os.clone(),
        target_os: info.target_os.clone(),
        file_size: info.file_size,
        file_size_human: info.file_size_human.clone(),
        cert_sha256: info
            .certificates
            .iter()
            .filter_map(|c| c.sha256.clone())
            .collect(),
        game_title_id: info.game.as_ref().and_then(|g| g.title_id.clone()),
        game_distribution: info.game.as_ref().and_then(|g| g.distribution.clone()),
        game_region: info.game.as_ref().and_then(|g| g.region.clone()),
        game_trophy_count: info.game.as_ref().and_then(|g| g.trophies.as_ref().map(|t| t.total)),
    }
}

/// 计算两个 PackageInfo 的全量结构化差异
pub fn diff_packages(old: &PackageInfo, new: &PackageInfo) -> PackageDiff {
    let old_sum = summarize(old);
    let new_sum = summarize(new);

    let size_delta_bytes = (new.file_size as i64) - (old.file_size as i64);
    let size_delta_percent = if old.file_size > 0 {
        (size_delta_bytes as f64 * 100.0 / old.file_size as f64) as f32
    } else {
        0.0
    };
    let size_delta_human = format_signed_bytes(size_delta_bytes);

    let package_id_changed =
        old.package_id.is_some() && new.package_id.is_some() && old.package_id != new.package_id;

    let old_certs: BTreeSet<&str> = old_sum.cert_sha256.iter().map(String::as_str).collect();
    let new_certs: BTreeSet<&str> = new_sum.cert_sha256.iter().map(String::as_str).collect();
    let signing_changed = (!old_certs.is_empty() || !new_certs.is_empty()) && old_certs != new_certs;

    // 1. 体积构成段差异
    let mut seg_map: BTreeMap<String, (String, u64, u64)> = BTreeMap::new();
    for s in &old.size_breakdown {
        seg_map
            .entry(s.key.clone())
            .or_insert_with(|| (s.label.clone(), 0, 0))
            .1 += s.bytes;
    }
    for s in &new.size_breakdown {
        seg_map
            .entry(s.key.clone())
            .or_insert_with(|| (s.label.clone(), 0, 0))
            .2 += s.bytes;
    }
    let mut segment_deltas: Vec<SegmentDelta> = seg_map
        .into_iter()
        .map(|(key, (label, ob, nb))| SegmentDelta {
            key,
            label,
            old_bytes: ob,
            new_bytes: nb,
            delta_bytes: (nb as i64) - (ob as i64),
        })
        .collect();
    segment_deltas.sort_by(|a, b| b.delta_bytes.abs().cmp(&a.delta_bytes.abs()));

    // 2. 权限差异（带风险分级）
    let old_perm_set: BTreeSet<&str> = old.permissions.iter().map(String::as_str).collect();
    let new_perm_set: BTreeSet<&str> = new.permissions.iter().map(String::as_str).collect();
    let permissions_added: Vec<PermissionInfo> = new
        .permission_details
        .iter()
        .filter(|p| !old_perm_set.contains(p.name.as_str()))
        .cloned()
        .collect();
    let permissions_removed: Vec<PermissionInfo> = old
        .permission_details
        .iter()
        .filter(|p| !new_perm_set.contains(p.name.as_str()))
        .cloned()
        .collect();

    // 3. SDK / 框架差异
    let old_rules: BTreeSet<String> = old
        .detected_rules
        .iter()
        .map(|r| format!("[{}] {}", r.category, r.name))
        .collect();
    let new_rules: BTreeSet<String> = new
        .detected_rules
        .iter()
        .map(|r| format!("[{}] {}", r.category, r.name))
        .collect();
    let rules_added: Vec<String> = new_rules.difference(&old_rules).cloned().collect();
    let rules_removed: Vec<String> = old_rules.difference(&new_rules).cloned().collect();

    // 4. 原生库差异
    let mut old_libs: BTreeMap<(String, String), u64> = BTreeMap::new();
    for l in &old.native_libs {
        old_libs.insert((l.abi.clone(), l.name.clone()), l.size);
    }
    let mut new_libs: BTreeMap<(String, String), u64> = BTreeMap::new();
    for l in &new.native_libs {
        new_libs.insert((l.abi.clone(), l.name.clone()), l.size);
    }
    let mut native_libs_added = Vec::new();
    let mut native_libs_removed = Vec::new();
    let mut native_libs_resized = Vec::new();

    for ((abi, name), &nsz) in &new_libs {
        match old_libs.get(&(abi.clone(), name.clone())) {
            None => native_libs_added.push(NativeLibDelta {
                abi: abi.clone(),
                name: name.clone(),
                old_size: 0,
                new_size: nsz,
                delta_bytes: nsz as i64,
            }),
            Some(&osz) if osz != nsz => native_libs_resized.push(NativeLibDelta {
                abi: abi.clone(),
                name: name.clone(),
                old_size: osz,
                new_size: nsz,
                delta_bytes: (nsz as i64) - (osz as i64),
            }),
            _ => {}
        }
    }
    for ((abi, name), &osz) in &old_libs {
        if !new_libs.contains_key(&(abi.clone(), name.clone())) {
            native_libs_removed.push(NativeLibDelta {
                abi: abi.clone(),
                name: name.clone(),
                old_size: osz,
                new_size: 0,
                delta_bytes: -(osz as i64),
            });
        }
    }
    native_libs_added.sort_by(|a, b| b.new_size.cmp(&a.new_size));
    native_libs_removed.sort_by(|a, b| b.old_size.cmp(&a.old_size));
    native_libs_resized.sort_by(|a, b| b.delta_bytes.abs().cmp(&a.delta_bytes.abs()));

    // 5. Exported 组件差异
    let old_exp: BTreeSet<String> = old
        .components
        .iter()
        .filter(|c| c.exported == Some(true))
        .map(|c| format!("[{}] {}", c.kind, c.name))
        .collect();
    let new_exp: BTreeSet<String> = new
        .components
        .iter()
        .filter(|c| c.exported == Some(true))
        .map(|c| format!("[{}] {}", c.kind, c.name))
        .collect();
    let exported_added: Vec<String> = new_exp.difference(&old_exp).cloned().collect();
    let exported_removed: Vec<String> = old_exp.difference(&new_exp).cloned().collect();

    PackageDiff {
        old: old_sum,
        new: new_sum,
        size_delta_bytes,
        size_delta_human,
        size_delta_percent,
        package_id_changed,
        signing_changed,
        segment_deltas,
        permissions_added,
        permissions_removed,
        rules_added,
        rules_removed,
        native_libs_added,
        native_libs_removed,
        native_libs_resized,
        exported_added,
        exported_removed,
    }
}

/// 将双包 Diff 渲染为独立自适应深浅色 HTML 对比视图
pub fn render_diff_html(diff: &PackageDiff, custom_css: Option<&str>, lang: Lang) -> String {
    let zh = lang.strings().prefer_zh_desc;
    let mut h = String::with_capacity(16 * 1024);

    h.push_str("<!DOCTYPE html><html lang=\"");
    h.push_str(lang.strings().html_lang);
    h.push_str("\"><head><meta charset=\"UTF-8\"><style>");
    h.push_str(DIFF_CSS);
    if let Some(css) = custom_css {
        h.push('\n');
        h.push_str(css);
    }
    h.push_str("</style></head><body><main class=\"container\">");

    // 顶部对比总览卡
    let delta_cls = if diff.size_delta_bytes > 0 {
        "delta-up"
    } else if diff.size_delta_bytes < 0 {
        "delta-down"
    } else {
        "delta-flat"
    };
    let title = if zh { "应用包版本对比 (Diff)" } else { "Package Comparison (Diff)" };
    h.push_str("<section class=\"card\"><div class=\"diff-head\"><h1>");
    h.push_str(title);
    h.push_str("</h1><span class=\"delta-pill ");
    h.push_str(delta_cls);
    h.push_str("\">");
    h.push_str(&format!(
        "{} ({:+.1}%)",
        esc(&diff.size_delta_human),
        diff.size_delta_percent
    ));
    h.push_str("</span></div>");

    h.push_str("<table class=\"cmp-table\"><thead><tr><th>");
    h.push_str(if zh { "维度" } else { "Metric" });
    h.push_str("</th><th>");
    h.push_str(if zh { "旧包 (Old)" } else { "Old Package" });
    h.push_str("</th><th>");
    h.push_str(if zh { "新包 (New)" } else { "New Package" });
    h.push_str("</th></tr></thead><tbody>");

    push_cmp_row(&mut h, if zh { "文件名" } else { "File" }, &diff.old.file_name, &diff.new.file_name, false);
    push_cmp_row(
        &mut h,
        if zh { "应用名" } else { "App Name" },
        diff.old.app_name.as_deref().unwrap_or("-"),
        diff.new.app_name.as_deref().unwrap_or("-"),
        false,
    );
    push_cmp_row(
        &mut h,
        if zh { "包名 / ID" } else { "Package ID" },
        diff.old.package_id.as_deref().unwrap_or("-"),
        diff.new.package_id.as_deref().unwrap_or("-"),
        diff.package_id_changed,
    );
    let old_ver = fmt_ver(&diff.old);
    let new_ver = fmt_ver(&diff.new);
    push_cmp_row(&mut h, if zh { "版本" } else { "Version" }, &old_ver, &new_ver, old_ver != new_ver);
    push_cmp_row(
        &mut h,
        if zh { "体积" } else { "Size" },
        &diff.old.file_size_human,
        &diff.new.file_size_human,
        diff.size_delta_bytes != 0,
    );
    push_cmp_row(
        &mut h,
        if zh { "最低系统" } else { "Min OS" },
        diff.old.min_os.as_deref().unwrap_or("-"),
        diff.new.min_os.as_deref().unwrap_or("-"),
        diff.old.min_os != diff.new.min_os,
    );
    push_cmp_row(
        &mut h,
        if zh { "目标系统" } else { "Target OS" },
        diff.old.target_os.as_deref().unwrap_or("-"),
        diff.new.target_os.as_deref().unwrap_or("-"),
        diff.old.target_os != diff.new.target_os,
    );
    if diff.old.game_title_id.is_some() || diff.new.game_title_id.is_some() {
        push_cmp_row(
            &mut h,
            "Title ID",
            diff.old.game_title_id.as_deref().unwrap_or("-"),
            diff.new.game_title_id.as_deref().unwrap_or("-"),
            diff.old.game_title_id != diff.new.game_title_id,
        );
    }
    if diff.old.game_distribution.is_some() || diff.new.game_distribution.is_some() {
        push_cmp_row(
            &mut h,
            if zh { "签发 / 类型" } else { "Distribution" },
            diff.old.game_distribution.as_deref().unwrap_or("-"),
            diff.new.game_distribution.as_deref().unwrap_or("-"),
            diff.old.game_distribution != diff.new.game_distribution,
        );
    }
    if diff.old.game_region.is_some() || diff.new.game_region.is_some() {
        push_cmp_row(
            &mut h,
            if zh { "区服" } else { "Region" },
            diff.old.game_region.as_deref().unwrap_or("-"),
            diff.new.game_region.as_deref().unwrap_or("-"),
            diff.old.game_region != diff.new.game_region,
        );
    }
    if diff.old.game_trophy_count.is_some() || diff.new.game_trophy_count.is_some() {
        let ot = diff.old.game_trophy_count.map(|c| c.to_string()).unwrap_or_else(|| "-".to_string());
        let nt = diff.new.game_trophy_count.map(|c| c.to_string()).unwrap_or_else(|| "-".to_string());
        push_cmp_row(
            &mut h,
            if zh { "奖杯数量" } else { "Trophies" },
            &ot,
            &nt,
            ot != nt,
        );
    }
    h.push_str("</tbody></table></section>");

    // 签名/包名高危变更提示
    if diff.signing_changed || diff.package_id_changed {
        h.push_str("<section class=\"alert\">");
        if diff.signing_changed {
            h.push_str(if zh {
                "<div>⚠ 签名证书已变化，覆盖安装可能会失败。</div>"
            } else {
                "<div>⚠ Signing certificate changed; in-place upgrade may fail.</div>"
            });
        }
        if diff.package_id_changed {
            h.push_str(if zh {
                "<div>⚠ 两个应用包的 Package ID / Bundle ID 不一致。</div>"
            } else {
                "<div>⚠ Package ID / Bundle ID differs between the two packages.</div>"
            });
        }
        h.push_str("</section>");
    }

    // 体积构成分段变化
    if !diff.segment_deltas.is_empty() {
        h.push_str("<section class=\"card\"><h2>");
        h.push_str(if zh { "体积构成变化" } else { "Size Breakdown Delta" });
        h.push_str("</h2><table class=\"cmp-table\"><thead><tr><th>");
        h.push_str(if zh { "构成项" } else { "Segment" });
        h.push_str("</th><th>Old</th><th>New</th><th>Delta</th></tr></thead><tbody>");
        for seg in &diff.segment_deltas {
            let cls = if seg.delta_bytes > 0 {
                "txt-add"
            } else if seg.delta_bytes < 0 {
                "txt-del"
            } else {
                "muted"
            };
            h.push_str(&format!(
                "<tr><td><strong>{}</strong></td><td><code>{}</code></td><td><code>{}</code></td><td class=\"{cls}\"><code>{}</code></td></tr>",
                esc(&seg.label),
                esc(&format_bytes(seg.old_bytes)),
                esc(&format_bytes(seg.new_bytes)),
                esc(&format_signed_bytes(seg.delta_bytes))
            ));
        }
        h.push_str("</tbody></table></section>");
    }

    // 权限增删
    if !diff.permissions_added.is_empty() || !diff.permissions_removed.is_empty() {
        h.push_str("<section class=\"card\"><h2>");
        h.push_str(&format!(
            "{} (+{} / -{})",
            if zh { "权限变化" } else { "Permissions Diff" },
            diff.permissions_added.len(),
            diff.permissions_removed.len()
        ));
        h.push_str("</h2><ul class=\"diff-list\">");
        for p in &diff.permissions_added {
            let risk_tag = match p.risk.as_str() {
                "high" => if zh { " <span class=\"tag-high\">高危</span>" } else { " <span class=\"tag-high\">HIGH</span>" },
                "medium" => if zh { " <span class=\"tag-med\">中危</span>" } else { " <span class=\"tag-med\">MED</span>" },
                _ => "",
            };
            h.push_str(&format!(
                "<li class=\"row-add\"><code>+ {}</code>{risk_tag}</li>",
                esc(&p.name)
            ));
        }
        for p in &diff.permissions_removed {
            h.push_str(&format!(
                "<li class=\"row-del\"><code>- {}</code></li>",
                esc(&p.name)
            ));
        }
        h.push_str("</ul></section>");
    }

    // SDK / 框架增删
    if !diff.rules_added.is_empty() || !diff.rules_removed.is_empty() {
        h.push_str("<section class=\"card\"><h2>");
        h.push_str(&format!(
            "{} (+{} / -{})",
            if zh { "SDK / 框架变化" } else { "Frameworks & SDKs Diff" },
            diff.rules_added.len(),
            diff.rules_removed.len()
        ));
        h.push_str("</h2><ul class=\"diff-list\">");
        for r in &diff.rules_added {
            h.push_str(&format!("<li class=\"row-add\"><code>+ {}</code></li>", esc(r)));
        }
        for r in &diff.rules_removed {
            h.push_str(&format!("<li class=\"row-del\"><code>- {}</code></li>", esc(r)));
        }
        h.push_str("</ul></section>");
    }

    // 原生库增删与大小变动
    if !diff.native_libs_added.is_empty()
        || !diff.native_libs_removed.is_empty()
        || !diff.native_libs_resized.is_empty()
    {
        h.push_str("<section class=\"card\"><h2>");
        h.push_str(&format!(
            "{} (+{} / -{} / ~{})",
            if zh { "原生库 (.so / Frameworks) 变化" } else { "Native Libraries Diff" },
            diff.native_libs_added.len(),
            diff.native_libs_removed.len(),
            diff.native_libs_resized.len()
        ));
        h.push_str("</h2><ul class=\"diff-list\">");
        for l in &diff.native_libs_added {
            h.push_str(&format!(
                "<li class=\"row-add\"><code>+ [{}] {} (+{})</code></li>",
                esc(&l.abi),
                esc(&l.name),
                esc(&format_bytes(l.new_size))
            ));
        }
        for l in &diff.native_libs_removed {
            h.push_str(&format!(
                "<li class=\"row-del\"><code>- [{}] {} (-{})</code></li>",
                esc(&l.abi),
                esc(&l.name),
                esc(&format_bytes(l.old_size))
            ));
        }
        for l in diff.native_libs_resized.iter().take(60) {
            let cls = if l.delta_bytes > 0 { "row-add" } else { "row-del" };
            h.push_str(&format!(
                "<li class=\"{cls}\"><code>~ [{}] {} ({} → {}, {})</code></li>",
                esc(&l.abi),
                esc(&l.name),
                esc(&format_bytes(l.old_size)),
                esc(&format_bytes(l.new_size)),
                esc(&format_signed_bytes(l.delta_bytes))
            ));
        }
        h.push_str("</ul></section>");
    }

    // Exported 组件增删
    if !diff.exported_added.is_empty() || !diff.exported_removed.is_empty() {
        h.push_str("<section class=\"card\"><h2>");
        h.push_str(&format!(
            "{} (+{} / -{})",
            if zh { "导出组件 (Exported) 变化" } else { "Exported Components Diff" },
            diff.exported_added.len(),
            diff.exported_removed.len()
        ));
        h.push_str("</h2><ul class=\"diff-list\">");
        for c in &diff.exported_added {
            h.push_str(&format!("<li class=\"row-add\"><code>+ {}</code></li>", esc(c)));
        }
        for c in &diff.exported_removed {
            h.push_str(&format!("<li class=\"row-del\"><code>- {}</code></li>", esc(c)));
        }
        h.push_str("</ul></section>");
    }

    // 若除体积外完全无结构变化，给一个干净的提示
    if diff.permissions_added.is_empty()
        && diff.permissions_removed.is_empty()
        && diff.rules_added.is_empty()
        && diff.rules_removed.is_empty()
        && diff.native_libs_added.is_empty()
        && diff.native_libs_removed.is_empty()
        && diff.native_libs_resized.is_empty()
        && diff.exported_added.is_empty()
        && diff.exported_removed.is_empty()
    {
        h.push_str("<section class=\"card muted\">");
        h.push_str(if zh {
            "权限、识别 SDK、原生库与导出组件均未发现变化。"
        } else {
            "No changes detected across permissions, detected SDKs, native libraries, or exported components."
        });
        h.push_str("</section>");
    }

    h.push_str(&format!(
        "<footer class=\"footer\"><a class=\"footer-link\" href=\"https://github.com/lx8s8/applook\" target=\"_blank\" rel=\"noopener\">AppLook v{}</a> · Diff Report</footer></main></body></html>",
        env!("CARGO_PKG_VERSION")
    ));
    h
}

/// 生成结构化 Markdown 审计报告（适合贴入 PR / Release Notes / 安全评审工单）
pub fn render_package_markdown(info: &PackageInfo, lang: Lang) -> String {
    let zh = lang.strings().prefer_zh_desc;
    let mut md = String::with_capacity(4096);
    let title = info
        .app_name
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(&info.file_name);

    md.push_str(&format!("# {title} (`{}`)\n\n", info.badge));

    md.push_str(if zh { "## 基本信息\n\n| 字段 | 值 |\n|---|---|\n" } else { "## Summary\n\n| Field | Value |\n|---|---|\n" });
    md.push_str(&format!("| Format | {} |\n", info.kind_label));
    md.push_str(&format!("| File | `{}` ({}, {} bytes) |\n", info.file_name, info.file_size_human, info.file_size));
    if let Some(sha) = &info.file_sha256 {
        md.push_str(&format!("| File SHA-256 | `{sha}` |\n"));
    }
    if let Some(pkg) = &info.package_id {
        md.push_str(&format!("| Package ID | `{pkg}` |\n"));
    }
    if info.version_name.is_some() || info.version_code.is_some() {
        md.push_str(&format!(
            "| Version | {} ({}) |\n",
            info.version_name.as_deref().unwrap_or("-"),
            info.version_code.as_deref().unwrap_or("-")
        ));
    }
    if let Some(min) = &info.min_os {
        md.push_str(&format!("| Min OS | {min} |\n"));
    }
    if let Some(target) = &info.target_os {
        md.push_str(&format!("| Target OS | {target} |\n"));
    }
    if !info.architectures.is_empty() {
        md.push_str(&format!("| Architectures | `{}` |\n", info.architectures.join("`, `")));
    }
    if !info.signature_schemes.is_empty() {
        md.push_str(&format!("| Signatures | {} |\n", info.signature_schemes.join(", ")));
    }
    if !info.tech_tags.is_empty() {
        md.push_str(&format!("| Tags | {} |\n", info.tech_tags.join(", ")));
    }
    if let Some(g) = &info.game {
        md.push_str(&format!("| Console | {} ({}) |\n", g.console, g.container.as_deref().unwrap_or("-")));
        if let Some(tid) = &g.title_id {
            md.push_str(&format!("| Title ID | `{tid}` |\n"));
        }
        if let Some(cid) = &g.content_id {
            md.push_str(&format!("| Content ID | `{cid}` |\n"));
        }
        if let Some(concept) = &g.concept_id {
            md.push_str(&format!("| Concept ID | `{concept}` |\n"));
        }
        if let Some(mid) = &g.media_id {
            md.push_str(&format!("| Media ID | `{mid}` |\n"));
        }
        if let Some(reg) = &g.region {
            md.push_str(&format!("| Region | {reg} |\n"));
        }
        if let Some(cat) = &g.category {
            md.push_str(&format!("| Category | {cat} |\n"));
        }
        if let Some(dist) = &g.distribution {
            md.push_str(&format!("| Signature / Type | {dist} |\n"));
        }
        if let Some(fw) = &g.required_firmware {
            md.push_str(&format!("| Min. System | {fw} |\n"));
        }
        if let Some(sdk) = &g.sdk_version {
            md.push_str(&format!("| SDK | {sdk} |\n"));
        }
        if let Some(pfs) = &g.pfs_image_summary {
            md.push_str(&format!("| PFS Image | {pfs} |\n"));
        }
        if let Some(sug) = &g.suggested_filename {
            md.push_str(&format!("| Suggested Filename | `{sug}` |\n"));
        }
    }
    md.push('\n');

    if !info.warnings.is_empty() {
        md.push_str(if zh { "## 安全提示与告警\n\n" } else { "## Warnings\n\n" });
        for w in &info.warnings {
            md.push_str(&format!("- ⚠ {w}\n"));
        }
        md.push('\n');
    }

    if !info.size_breakdown.is_empty() {
        md.push_str(if zh {
            "## 包体积构成\n\n| 类别 | 大小 | 占比 |\n|---|---|---|\n"
        } else {
            "## Size Breakdown\n\n| Segment | Size | Share |\n|---|---|---|\n"
        });
        for s in &info.size_breakdown {
            md.push_str(&format!("| {} | {} | {:.1}% |\n", s.label, s.bytes_human, s.percent));
        }
        md.push('\n');
    }

    if !info.certificates.is_empty() {
        md.push_str(if zh { "## 签名证书\n\n" } else { "## Signing Certificates\n\n" });
        for c in &info.certificates {
            let scheme = c.scheme.as_deref().map(|s| format!(" [{s}]")).unwrap_or_default();
            md.push_str(&format!("- **{}**{scheme}\n", c.subject));
            if let Some(v) = &c.sha256 {
                md.push_str(&format!("  - SHA-256: `{v}`\n"));
            }
            if let Some(v) = &c.sha1 {
                md.push_str(&format!("  - SHA-1: `{v}`\n"));
            }
            if let Some(v) = &c.md5 {
                md.push_str(&format!("  - MD5: `{v}`\n"));
            }
        }
        md.push('\n');
    }

    if !info.detected_rules.is_empty() {
        md.push_str(&format!(
            "## {} ({})\n\n",
            if zh { "识别的框架 / SDK" } else { "Detected Frameworks / SDKs" },
            info.detected_rules.len()
        ));
        for r in &info.detected_rules {
            md.push_str(&format!("- `[{}]` **{}** (`{}`)\n", r.category, r.name, r.source));
        }
        md.push('\n');
    }

    if !info.native_libs.is_empty() {
        md.push_str(&format!(
            "## {} ({})\n\n| ABI | Library | Size | Alignment / Format | SDK |\n|---|---|---|---|---|\n",
            if zh { "原生库" } else { "Native Libraries" },
            info.native_libs.len()
        ));
        for l in info.native_libs.iter().take(100) {
            md.push_str(&format!(
                "| `{}` | `{}` | {} | {} | {} |\n",
                l.abi,
                l.name,
                l.size_human,
                l.alignment_note
                    .as_deref()
                    .or(l.format_info.as_deref())
                    .unwrap_or("-"),
                l.rule_label.as_deref().unwrap_or("-")
            ));
        }
        md.push('\n');
    }

    if !info.permission_details.is_empty() {
        let high = info.permission_details.iter().filter(|p| p.risk == "high").count();
        let med = info.permission_details.iter().filter(|p| p.risk == "medium").count();
        md.push_str(&format!(
            "## {} ({} · High: {high}, Medium: {med})\n\n",
            if zh { "权限清单" } else { "Permissions" },
            info.permission_details.len()
        ));
        for p in &info.permission_details {
            let desc = if zh {
                p.desc_zh.as_deref().or(p.desc_en.as_deref())
            } else {
                p.desc_en.as_deref().or(p.desc_zh.as_deref())
            };
            let prefix = match p.risk.as_str() {
                "high" => "**[HIGH]** ",
                "medium" => "**[MED]** ",
                _ => "",
            };
            match desc {
                Some(d) => md.push_str(&format!("- {prefix}`{}` — {d}\n", p.name)),
                None => md.push_str(&format!("- `{}`\n", p.name)),
            }
        }
        md.push('\n');
    }

    if let Some(g) = &info.game {
        if let Some(tr) = &g.trophies {
            if tr.total > 0 {
                md.push_str(&format!(
                    "## {} ({} · 🏆{} 🥇{} 🥈{} 🥉{})\n\n",
                    if zh { "奖杯列表" } else { "Trophies" },
                    tr.total,
                    tr.platinum,
                    tr.gold,
                    tr.silver,
                    tr.bronze
                ));
                if let Some(np) = &tr.np_comm_id {
                    md.push_str(&format!("- NP Communication ID: `{np}`\n\n"));
                }
                md.push_str("| ID | Grade | Name | Detail |\n|---|---|---|---|\n");
                for item in tr.items.iter().take(100) {
                    let hidden = if item.hidden { " (Hidden)" } else { "" };
                    let det = item.detail.as_deref().unwrap_or("-").replace('|', "\\|");
                    md.push_str(&format!(
                        "| `{}` | {} | {}{} | {} |\n",
                        item.id,
                        item.grade,
                        item.name.replace('|', "\\|"),
                        hidden,
                        det
                    ));
                }
                md.push('\n');
            }
        }
        if !g.files.is_empty() {
            md.push_str(&format!(
                "## {} ({})\n\n| Path | Type | Size |\n|---|---|---|\n",
                if zh { "包内文件清单" } else { "Package Files" },
                g.files.len()
            ));
            for f in g.files.iter().take(100) {
                md.push_str(&format!(
                    "| `{}` | {} | {} |\n",
                    f.path,
                    f.codec.as_deref().unwrap_or("-"),
                    f.size_human
                ));
            }
            md.push('\n');
        }
    }

    md.push_str(&format!("---\n*Generated by AppLook v{}*\n", env!("CARGO_PKG_VERSION")));
    md
}

fn fmt_ver(s: &PackageSummary) -> String {
    match (&s.version_name, &s.version_code) {
        (Some(vn), Some(vc)) if vn != vc => format!("{vn} ({vc})"),
        (Some(vn), _) => vn.clone(),
        (None, Some(vc)) => vc.clone(),
        _ => "-".to_string(),
    }
}

fn format_signed_bytes(delta: i64) -> String {
    if delta > 0 {
        format!("+{}", format_bytes(delta as u64))
    } else if delta < 0 {
        format!("-{}", format_bytes(delta.unsigned_abs()))
    } else {
        "0 B".to_string()
    }
}

fn push_cmp_row(h: &mut String, label: &str, old_v: &str, new_v: &str, highlight: bool) {
    let cls = if highlight { " class=\"changed\"" } else { "" };
    h.push_str(&format!(
        "<tr{cls}><th>{}</th><td><code>{}</code></td><td><code>{}</code></td></tr>",
        esc(label),
        esc(old_v),
        esc(new_v)
    ));
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const DIFF_CSS: &str = r#"
:root {
  --bg: #f4f5f7; --card: #ffffff; --text: #181a1f; --muted: #606774;
  --border: #e2e5ea; --code-bg: #eff1f5;
  --add-bg: rgba(22,163,74,0.12); --add-fg: #15803d;
  --del-bg: rgba(220,38,38,0.12); --del-fg: #dc2626;
  --warn-bg: #fff4e5; --warn-border: #f0b45b; --warn-text: #8c4a00;
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #1c1d21; --card: #26282e; --text: #eef0f4; --muted: #9da4b2;
    --border: #383b44; --code-bg: #1e2026;
    --add-bg: rgba(74,222,128,0.14); --add-fg: #4ade80;
    --del-bg: rgba(248,113,113,0.14); --del-fg: #f87171;
    --warn-bg: #3b2a17; --warn-border: #8a5a19; --warn-text: #ffd599;
  }
}
* { box-sizing: border-box; }
body { margin: 0; padding: 16px; background: var(--bg); color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "PingFang SC", "Segoe UI", sans-serif;
  font-size: 13px; line-height: 1.5; }
.container { max-width: 900px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }
.card { background: var(--card); border: 1px solid var(--border); border-radius: 12px; padding: 14px 16px; }
.diff-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; margin-bottom: 10px; }
h1 { margin: 0; font-size: 17px; }
h2 { margin: 0 0 10px; font-size: 12px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.4px; }
.delta-pill { padding: 3px 10px; border-radius: 999px; font-weight: 700; font-size: 12px; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }
.delta-up { background: var(--del-bg); color: var(--del-fg); }
.delta-down { background: var(--add-bg); color: var(--add-fg); }
.delta-flat { background: var(--code-bg); color: var(--muted); }
.alert { background: var(--warn-bg); border: 1px solid var(--warn-border); color: var(--warn-text);
  border-radius: 10px; padding: 10px 14px; font-weight: 600; display: flex; flex-direction: column; gap: 4px; }
.cmp-table { width: 100%; border-collapse: collapse; font-size: 12px; }
.cmp-table th, .cmp-table td { text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--border); word-break: break-all; }
.cmp-table thead th { background: var(--code-bg); color: var(--muted); font-size: 11px; }
.cmp-table tr.changed td { font-weight: 600; }
.txt-add { color: var(--del-fg); font-weight: 600; }
.txt-del { color: var(--add-fg); font-weight: 600; }
.muted { color: var(--muted); }
.diff-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; max-height: 300px; overflow-y: auto; }
.diff-list li { padding: 4px 8px; border-radius: 6px; font-size: 12px; word-break: break-all; }
.row-add { background: var(--add-bg); color: var(--add-fg); }
.row-del { background: var(--del-bg); color: var(--del-fg); }
.tag-high { background: #dc2626; color: #fff; padding: 0 5px; border-radius: 4px; font-size: 10px; font-weight: 700; }
.tag-med { background: #d97706; color: #fff; padding: 0 5px; border-radius: 4px; font-size: 10px; font-weight: 700; }
code { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 11.5px; }
.footer { text-align: center; font-size: 11px; color: var(--muted); padding: 4px 0 8px; }
.footer-link { color: inherit; text-decoration: none; }
.footer-link:hover { text-decoration: underline; }
"#;
