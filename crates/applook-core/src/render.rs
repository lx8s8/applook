//! 自适应深浅色 HTML 预览生成器（融合 QLAppBundle + LibChecker + BinaryExplorer 视觉布局，支持 14 国语言与 100% 离线交互弹窗）

use crate::i18n::{Lang, Strings};
use crate::model::{ExpireStatus, KeyValue, PackageInfo};

/// 将 PackageInfo 渲染为独立完整的 HTML 文档（自动探测系统语言）
pub fn render_package_html(info: &PackageInfo, custom_css: Option<&str>) -> String {
    render_package_html_localized(info, custom_css, Lang::detect_system())
}

/// 将 PackageInfo 按指定语言渲染为独立完整的 HTML 文档
pub fn render_package_html_localized(
    info: &PackageInfo,
    custom_css: Option<&str>,
    lang: Lang,
) -> String {
    let t: &Strings = lang.strings();
    if let Some(game) = &info.game {
        return crate::render_game::render_game_html(info, game, custom_css, lang);
    }
    let mut html = String::with_capacity(28 * 1024);

    html.push_str("<!DOCTYPE html><html lang=\"");
    html.push_str(t.html_lang);
    html.push_str("\" dir=\"");
    html.push_str(t.dir);
    html.push_str("\"><head><meta charset=\"UTF-8\">");
    html.push_str("<meta name=\"color-scheme\" content=\"light dark\">");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">");
    html.push_str("<style>");
    html.push_str(DEFAULT_CSS);
    if let Some(extra) = custom_css {
        html.push('\n');
        html.push_str(extra);
    }
    html.push_str("</style></head><body><main class=\"container\">");

    // 1. 头部应用卡片
    let platform_class = match info.platform.as_str() {
        "Android" => "badge-android",
        "Apple" => "badge-apple",
        "HarmonyOS" => "badge-harmony",
        "Windows" => "badge-windows",
        _ => "badge-default",
    };

    html.push_str("<section class=\"hero\">");
    html.push_str("<div class=\"icon-wrap\">");
    if let Some(b64) = &info.icon_png_base64 {
        html.push_str("<img class=\"app-icon\" alt=\"App Icon\" src=\"data:image/png;base64,");
        html.push_str(b64);
        html.push_str("\"/>");
    } else {
        html.push_str("<div class=\"icon-fallback ");
        html.push_str(platform_class);
        html.push_str("\">");
        html.push_str(&escape_html(&info.badge));
        html.push_str("</div>");
    }
    html.push_str("</div>");

    html.push_str("<div class=\"hero-meta\">");
    html.push_str("<div class=\"title-row\">");
    let display_name = info
        .app_name
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(&info.file_name);
    html.push_str("<h1 class=\"app-title\">");
    html.push_str(&escape_html(display_name));
    html.push_str("</h1>");
    html.push_str("<span class=\"badge ");
    html.push_str(platform_class);
    html.push_str("\">");
    html.push_str(&escape_html(&info.badge));
    html.push_str("</span>");
    if info.debuggable == Some(true) {
        html.push_str("<span class=\"badge badge-warn\">DEBUG</span>");
    }
    html.push_str("</div>");

    if let Some(pkg) = &info.package_id {
        html.push_str("<div class=\"pkg-id-row\"><span class=\"pkg-id\">");
        html.push_str(&escape_html(pkg));
        html.push_str("</span><button type=\"button\" class=\"copy-mini\" data-copy=\"");
        html.push_str(&escape_html(pkg));
        html.push_str("\" title=\"Copy\">📋</button></div>");
    }

    // 核心属性摘要网格
    html.push_str("<div class=\"kv-grid\">");
    let ver_str = match (&info.version_name, &info.version_code) {
        (Some(vn), Some(vc)) if vn != vc => Some(format!("{vn} ({vc})")),
        (Some(vn), _) => Some(vn.clone()),
        (None, Some(vc)) => Some(vc.clone()),
        _ => None,
    };
    if let Some(v) = ver_str {
        push_grid_item(&mut html, t.version, &v);
    }
    push_grid_item(&mut html, t.size, &info.file_size_human);
    if let Some(min) = &info.min_os {
        push_grid_item(&mut html, t.min_os, min);
    }
    if let Some(target) = &info.target_os {
        push_grid_item(&mut html, t.target_os, target);
    }
    if let Some(sdk) = &info.compile_sdk {
        push_grid_item(&mut html, t.compile_sdk, sdk);
    }
    if let Some(pub_name) = &info.publisher {
        push_grid_item(&mut html, t.publisher, pub_name);
    }
    if let Some(ext) = &info.extension_type {
        push_grid_item(&mut html, t.extension_type, ext);
    }
    if let Some(p16) = &info.page_16kb_summary {
        push_grid_item(&mut html, t.page_16kb, p16);
    }
    if info.dex_count > 0 {
        push_grid_item(&mut html, t.dex_count, &info.dex_count.to_string());
    }
    html.push_str("</div>");

    // 架构、设备、签名与技术特征标签（对标 LibChecker 特性徽标）
    if !info.architectures.is_empty()
        || !info.device_families.is_empty()
        || !info.signature_schemes.is_empty()
        || !info.tech_tags.is_empty()
    {
        html.push_str("<div class=\"pills\">");
        for arch in &info.architectures {
            push_pill(&mut html, arch, "pill-arch");
        }
        for dev in &info.device_families {
            push_pill(&mut html, dev, "pill-dev");
        }
        for sig in &info.signature_schemes {
            push_pill(&mut html, &format!("Sig {sig}"), "pill-sig");
        }
        for tag in &info.tech_tags {
            let cls = if tag.starts_with("加固") || tag.contains("非 16KB") || tag.contains("32-bit Only") {
                "pill-danger"
            } else if tag.contains("✓") || tag.contains("Pure 64") || tag.contains("Decrypted") {
                "pill-sig"
            } else {
                "pill-tech"
            };
            push_pill(&mut html, tag, cls);
        }
        html.push_str("</div>");
    }

    html.push_str("</div></section>");

    // 2. 警告条
    if !info.warnings.is_empty() {
        html.push_str("<section class=\"alert\">");
        for w in &info.warnings {
            html.push_str("<div>⚠ ");
            html.push_str(&escape_html(w));
            html.push_str("</div>");
        }
        html.push_str("</section>");
    }

    // 2.5 包体积构成可视化条（GitHub Language-Bar 风格）
    if !info.size_breakdown.is_empty() {
        let bd_title = if t.prefer_zh_desc {
            "包体积构成"
        } else {
            "Package Size Breakdown"
        };
        html.push_str("<section class=\"card\"><div class=\"card-head\"><h2>");
        html.push_str(bd_title);
        html.push_str("</h2><span class=\"card-hint\">");
        html.push_str(&escape_html(&info.file_size_human));
        html.push_str("</span></div><div class=\"size-bar\">");
        for seg in &info.size_breakdown {
            if seg.percent < 0.2 {
                continue;
            }
            let color = breakdown_segment_color(&seg.key);
            html.push_str(&format!(
                "<span class=\"size-seg\" style=\"width:{:.2}%;background:{};\" title=\"{}: {} ({:.1}%)\"></span>",
                seg.percent,
                color,
                escape_html(&seg.label),
                escape_html(&seg.bytes_human),
                seg.percent
            ));
        }
        html.push_str("</div><div class=\"size-legend\">");
        for seg in &info.size_breakdown {
            let color = breakdown_segment_color(&seg.key);
            html.push_str(&format!(
                "<span class=\"size-item\"><span class=\"size-dot\" style=\"background:{};\"></span><span class=\"size-lbl\">{}</span><span class=\"size-val\">{} ({:.1}%)</span></span>",
                color,
                escape_html(&seg.label),
                escape_html(&seg.bytes_human),
                seg.percent
            ));
        }
        html.push_str("</div></section>");
    }

    // 3. 识别出的 SDK / 框架 / 加固特征（LibChecker 风格可点击规则卡片）
    if !info.detected_rules.is_empty() {
        let has_any_detail = info
            .detected_rules
            .iter()
            .any(|r| r.rule_id.as_deref().is_some_and(|id| info.rule_details.contains_key(id)));
        html.push_str("<section class=\"card\"><div class=\"card-head\"><h2>");
        html.push_str(&escape_html(t.detected_rules_title));
        html.push_str(" (");
        html.push_str(&info.detected_rules.len().to_string());
        html.push_str(")</h2>");
        if has_any_detail {
            html.push_str("<span class=\"card-hint\">");
            html.push_str(&escape_html(t.click_rule_hint));
            html.push_str("</span>");
        }
        html.push_str("</div><div class=\"rule-grid\">");
        for rule in &info.detected_rules {
            let cat_cls = category_badge_class(&rule.category);
            let clickable_id = rule
                .rule_id
                .as_deref()
                .filter(|id| info.rule_details.contains_key(*id));
            if let Some(rid) = clickable_id {
                html.push_str("<button type=\"button\" class=\"rule-chip rule-clickable\" data-rule-id=\"");
                html.push_str(&escape_html(rid));
                html.push_str("\" data-matched=\"");
                html.push_str(&escape_html(&rule.source));
                html.push_str("\" title=\"");
                html.push_str(&escape_html(t.tooltip_rule_detail));
                html.push_str("\">");
            } else {
                html.push_str("<div class=\"rule-chip\">");
            }
            html.push_str("<span class=\"rule-cat ");
            html.push_str(cat_cls);
            html.push_str("\">");
            html.push_str(&escape_html(&rule.category));
            html.push_str("</span>");
            html.push_str("<span class=\"rule-name\">");
            html.push_str(&escape_html(&rule.name));
            html.push_str("</span>");
            html.push_str("<span class=\"rule-src\">");
            html.push_str(&escape_html(&rule.source));
            html.push_str("</span>");
            if clickable_id.is_some() {
                html.push_str("<span class=\"info-dot\" aria-hidden=\"true\">ⓘ</span></button>");
            } else {
                html.push_str("</div>");
            }
        }
        html.push_str("</div></section>");
    }

    // 描述信息 & Archive Notes
    if let Some(desc) = &info.description {
        html.push_str("<section class=\"card\"><h2>");
        html.push_str(&escape_html(t.description));
        html.push_str("</h2><p class=\"desc\">");
        html.push_str(&escape_html(desc));
        html.push_str("</p></section>");
    }
    if let Some(comment) = &info.archive_comment {
        html.push_str("<section class=\"card\"><h2>Archive Notes</h2><pre class=\"code-block\">");
        html.push_str(&escape_html(comment));
        html.push_str("</pre></section>");
    }

    // 4. iOS Mach-O 主二进制体检（参考 BinaryExplorer / IPAAuditor）
    if let Some(m) = &info.macho {
        html.push_str("<section class=\"card\"><h2>");
        html.push_str(&escape_html(t.macho_title));
        html.push_str("</h2><table class=\"kv-table compact\">");
        push_tr_code(&mut html, t.executable, &m.executable_name);
        if !m.architectures.is_empty() {
            push_tr(&mut html, t.arch_slices, &m.architectures.join(", "));
        }
        if let Some(enc) = m.encrypted {
            let (txt, cls) = if enc {
                (t.fairplay_encrypted, "status-expiring")
            } else {
                (t.decrypted, "status-valid")
            };
            html.push_str("<tr><th>");
            html.push_str(&escape_html(t.encryption));
            html.push_str("</th><td><strong class=\"");
            html.push_str(cls);
            html.push_str("\">");
            html.push_str(&escape_html(txt));
            html.push_str("</strong></td></tr>");
        }
        if let Some(pie) = m.pie {
            let (txt, cls) = if pie {
                (t.pie_enabled, "status-valid")
            } else {
                (t.pie_disabled, "status-expired")
            };
            html.push_str("<tr><th>");
            html.push_str(&escape_html(t.pie_protection));
            html.push_str("</th><td><span class=\"");
            html.push_str(cls);
            html.push_str("\">");
            html.push_str(&escape_html(txt));
            html.push_str("</span></td></tr>");
        }
        let runtime = match (m.uses_swift, m.uses_objc) {
            (true, true) => "Swift + Objective-C",
            (true, false) => "Swift",
            (false, true) => "Objective-C",
            (false, false) => "Native / C++",
        };
        push_tr(&mut html, t.runtime, runtime);
        if !m.rpaths.is_empty() {
            push_tr_code(&mut html, "RPATH", &m.rpaths.join(", "));
        }
        html.push_str("</table>");

        if !m.linked_dylibs.is_empty() {
            let title = format!("{} ({})", t.linked_dylibs, m.linked_dylibs.len());
            render_collapsible_list(&mut html, &title, &m.linked_dylibs, false);
        }
        html.push_str("</section>");
    }

    // 5. 原生库明细：默认展开，顶部按架构提供 Tab 切换（点选切换架构，避免多 ABI 全量纵向占满页面）
    if !info.native_libs.is_empty() {
        let is_android = info.platform == "Android";

        // 按架构分组并排序（优先 64 位 ARM -> 32 位 ARM -> x86_64 -> x86 -> 其他）
        let mut grouped: std::collections::BTreeMap<String, Vec<&crate::model::NativeLibInfo>> =
            std::collections::BTreeMap::new();
        for lib in &info.native_libs {
            grouped.entry(lib.abi.clone()).or_default().push(lib);
        }
        let mut groups: Vec<(String, Vec<&crate::model::NativeLibInfo>)> =
            grouped.into_iter().collect();
        groups.sort_by_key(|(abi, _)| abi_sort_rank(abi));

        let title = if is_android {
            format!(
                "{} ({} {} · {} {})",
                t.native_libs_android,
                info.native_libs.len(),
                t.unit_libs,
                groups.len(),
                t.unit_archs
            )
        } else {
            format!(
                "{} ({} {} · {} {})",
                t.native_libs_apple,
                info.native_libs.len(),
                t.unit_libs,
                groups.len(),
                t.unit_groups
            )
        };

        // 始终默认展开，内部采用纯 CSS Radio Tab 实现零 JS 依赖的架构切换
        html.push_str("<section class=\"card\"><details open><summary>");
        html.push_str(&escape_html(&title));
        html.push_str("</summary>");

        // 动态输出每个架构 Tab 的选中切换规则，支持任意数量的架构且在 Quick Look 沙箱内 100% 原生可用
        html.push_str("<style>");
        for idx in 0..groups.len() {
            html.push_str(&format!(
                "#abi-tab-{idx}:checked ~ .abi-tabbar label[for=\"abi-tab-{idx}\"] {{ background: var(--card); color: var(--text); border-color: #3b82f6; box-shadow: 0 2px 6px rgba(59,130,246,0.16); }}\n\
                 #abi-tab-{idx}:checked ~ .abi-panels .abi-panel[data-abi-idx=\"{idx}\"] {{ display: block; }}\n"
            ));
        }
        html.push_str("</style>");

        html.push_str("<div class=\"abi-tabs\">");
        for idx in 0..groups.len() {
            html.push_str(&format!(
                "<input type=\"radio\" class=\"abi-radio\" name=\"abi-tab-group\" id=\"abi-tab-{idx}\"{}/>",
                if idx == 0 { " checked" } else { "" }
            ));
        }

        // 顶部架构切换栏
        html.push_str("<div class=\"abi-tabbar\" role=\"tablist\">");
        for (idx, (abi, libs)) in groups.iter().enumerate() {
            let group_bytes: u64 = libs.iter().map(|l| l.size).sum();
            let group_size_str = crate::model::format_bytes(group_bytes);
            let dot_cls = if abi.contains("64") {
                "abi-dot abi-64"
            } else if abi.contains("arm") || abi == "x86" {
                "abi-dot abi-32"
            } else {
                "abi-dot"
            };
            html.push_str(&format!(
                "<label class=\"abi-tab\" for=\"abi-tab-{idx}\" role=\"tab\" title=\"{} ({} {} · {})\">",
                escape_html(abi),
                libs.len(),
                escape_html(t.unit_libs),
                escape_html(&group_size_str)
            ));
            html.push_str("<span class=\"");
            html.push_str(dot_cls);
            html.push_str("\"></span><span class=\"abi-tab-name\">");
            html.push_str(&escape_html(abi));
            html.push_str("</span><span class=\"abi-tab-cnt\">");
            html.push_str(&libs.len().to_string());
            html.push_str("</span></label>");
        }
        html.push_str("</div>");

        // 顶部离线搜索栏（同时过滤所有架构 Tab 中的原生库）
        let lib_ph = if t.prefer_zh_desc {
            "搜索 .so / 动态库 / SDK 名称…"
        } else {
            "Filter native libraries or SDKs..."
        };
        html.push_str(&format!(
            "<div class=\"filter-bar\"><input type=\"search\" class=\"filter-input\" data-filter-scope=\"native-libs\" placeholder=\"{}\" aria-label=\"{}\"/><span class=\"filter-count\" data-filter-count=\"native-libs\"></span></div>",
            escape_html(lib_ph),
            escape_html(lib_ph)
        ));

        // 各架构对应的内容面板（同一时间仅显示当前选中的 1 个架构）
        html.push_str("<div class=\"abi-panels\" data-filter-list=\"native-libs\">");
        for (idx, (abi, mut libs)) in groups.into_iter().enumerate() {
            libs.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
            let group_bytes: u64 = libs.iter().map(|l| l.size).sum();
            let group_size_str = crate::model::format_bytes(group_bytes);
            let total_16k_checked = libs.iter().filter(|l| l.page_16kb_aligned.is_some()).count();
            let total_16k_ok = libs.iter().filter(|l| l.page_16kb_aligned == Some(true)).count();

            let abi_badge_cls = if abi.contains("64") {
                "abi-badge abi-64"
            } else if abi.contains("arm") || abi == "x86" {
                "abi-badge abi-32"
            } else {
                "abi-badge"
            };

            html.push_str(&format!(
                "<div class=\"abi-panel abi-group\" data-abi-idx=\"{idx}\"><div class=\"abi-panel-bar\">"
            ));
            html.push_str("<span class=\"");
            html.push_str(abi_badge_cls);
            html.push_str("\">");
            html.push_str(&escape_html(&abi));
            html.push_str("</span>");
            html.push_str(&format!(
                "<span class=\"abi-meta\">{} {} · {} {}</span>",
                libs.len(),
                escape_html(t.unit_libs),
                escape_html(t.total_prefix),
                escape_html(&group_size_str)
            ));
            if is_android && total_16k_checked > 0 {
                let (cls, txt) = if total_16k_ok == total_16k_checked {
                    ("status-valid", format!("{} {total_16k_ok}/{total_16k_checked} ✓", t.align_16kb_prefix))
                } else {
                    ("status-expiring", format!("{} {total_16k_ok}/{total_16k_checked}", t.align_16kb_prefix))
                };
                html.push_str("<span class=\"abi-meta ");
                html.push_str(cls);
                html.push_str("\">· ");
                html.push_str(&escape_html(&txt));
                html.push_str("</span>");
            }
            html.push_str("</div>");

            html.push_str("<table class=\"data-table\"><thead><tr><th>");
            html.push_str(&escape_html(t.col_lib_name));
            html.push_str("</th><th>");
            html.push_str(&escape_html(t.col_size));
            html.push_str("</th>");
            if is_android {
                html.push_str("<th>");
                html.push_str(&escape_html(t.col_elf_16kb));
                html.push_str("</th>");
            }
            html.push_str("<th>");
            html.push_str(&escape_html(t.col_sdk));
            html.push_str("</th></tr></thead><tbody>");

            for lib in libs.iter().take(150) {
                html.push_str("<tr><td><code>");
                html.push_str(&escape_html(&lib.name));
                html.push_str("</code></td><td style=\"white-space:nowrap;\">");
                html.push_str(&escape_html(&lib.size_human));
                html.push_str("</td>");
                if is_android {
                    html.push_str("<td>");
                    if let Some(fmt) = &lib.format_info {
                        html.push_str(&escape_html(fmt));
                    }
                    if let Some(note) = &lib.alignment_note {
                        let cls = match lib.page_16kb_aligned {
                            Some(true) => "status-valid",
                            Some(false) => "status-expiring",
                            None => "muted-text",
                        };
                        html.push_str(" <span class=\"");
                        html.push_str(cls);
                        html.push_str("\">(");
                        html.push_str(&escape_html(note));
                        html.push_str(")</span>");
                    }
                    html.push_str("</td>");
                }
                html.push_str("<td>");
                if let Some(lbl) = &lib.rule_label {
                    if let Some(rid) = lib
                        .rule_id
                        .as_deref()
                        .filter(|id| info.rule_details.contains_key(*id))
                    {
                        html.push_str("<button type=\"button\" class=\"mini-tag tag-clickable\" data-rule-id=\"");
                        html.push_str(&escape_html(rid));
                        html.push_str("\" data-matched=\"");
                        html.push_str(&escape_html(&lib.name));
                        html.push_str("\" title=\"");
                        html.push_str(&escape_html(t.tooltip_rule_detail));
                        html.push_str("\">");
                        html.push_str(&escape_html(lbl));
                        html.push_str(" <span class=\"info-dot\">ⓘ</span></button>");
                    } else {
                        html.push_str("<span class=\"mini-tag\">");
                        html.push_str(&escape_html(lbl));
                        html.push_str("</span>");
                    }
                } else {
                    html.push_str("<span class=\"muted-text\">-</span>");
                }
                html.push_str("</td></tr>");
            }
            html.push_str("</tbody></table>");
            if libs.len() > 150 {
                html.push_str(&format!(
                    "<div class=\"sub-line muted-text\" style=\"padding:6px 8px;\">{} ({} {})</div>",
                    escape_html(t.top_150_prefix),
                    escape_html(t.top_150_total),
                    libs.len()
                ));
            }
            html.push_str("</div>");
        }
        html.push_str("</div></div></details></section>");
    }

    // 6. Android 组件概览、安全标志与四大组件明细
    if info.activities_count > 0
        || info.services_count > 0
        || info.receivers_count > 0
        || info.providers_count > 0
        || info.launch_activity.is_some()
        || info.allow_backup.is_some()
        || info.uses_cleartext_traffic.is_some()
    {
        html.push_str("<section class=\"card\"><h2>");
        html.push_str(&escape_html(t.android_components_title));
        html.push_str("</h2>");
        html.push_str("<div class=\"stat-row\">");
        push_stat(&mut html, "Activities", info.activities_count);
        push_stat(&mut html, "Services", info.services_count);
        push_stat(&mut html, "Receivers", info.receivers_count);
        push_stat(&mut html, "Providers", info.providers_count);
        html.push_str("</div>");

        if let Some(launcher) = &info.launch_activity {
            html.push_str("<div class=\"sub-line\"><strong>Launcher:</strong> <code>");
            html.push_str(&escape_html(launcher));
            html.push_str("</code></div>");
        }

        // 安全标志行
        let mut flags = Vec::new();
        if let Some(v) = info.allow_backup {
            flags.push(format!("allowBackup={v}"));
        }
        if let Some(v) = info.uses_cleartext_traffic {
            flags.push(format!("usesCleartextTraffic={v}"));
        }
        if let Some(v) = info.extract_native_libs {
            flags.push(format!("extractNativeLibs={v}"));
        }
        if !flags.is_empty() {
            html.push_str("<div class=\"sub-line\"><strong>");
            html.push_str(&escape_html(t.manifest_flags));
            html.push_str(":</strong> <code>");
            html.push_str(&escape_html(&flags.join(" · ")));
            html.push_str("</code></div>");
        }

        // 四大组件明细折叠区
        if !info.components.is_empty() {
            let exported_cnt = info
                .components
                .iter()
                .filter(|c| c.exported == Some(true))
                .count();
            html.push_str("<details class=\"inner-details\"><summary>");
            html.push_str(&format!(
                "{} ({} · {}: {})",
                escape_html(t.components_detail),
                info.components.len(),
                escape_html(t.exported_label),
                exported_cnt
            ));
            let comp_ph = if t.prefer_zh_desc {
                "搜索组件类名、类型或 SDK…"
            } else {
                "Filter components, types, or SDKs..."
            };
            html.push_str(&format!(
                "</summary><div class=\"filter-bar\"><input type=\"search\" class=\"filter-input\" data-filter-scope=\"android-comps\" placeholder=\"{}\" aria-label=\"{}\"/><span class=\"filter-count\" data-filter-count=\"android-comps\"></span></div><table class=\"data-table\" data-filter-list=\"android-comps\"><thead><tr><th>",
                escape_html(comp_ph),
                escape_html(comp_ph)
            ));
            html.push_str(&escape_html(t.col_type));
            html.push_str("</th><th>");
            html.push_str(&escape_html(t.col_class));
            html.push_str("</th><th>");
            html.push_str(&escape_html(t.col_status_sdk));
            html.push_str("</th></tr></thead><tbody>");
            for comp in &info.components {
                html.push_str("<tr><td><code>");
                html.push_str(&escape_html(&comp.kind));
                html.push_str("</code></td><td><code>");
                html.push_str(&escape_html(&comp.name));
                html.push_str("</code></td><td>");
                if comp.exported == Some(true) {
                    html.push_str("<span class=\"mini-tag tag-warn\">exported</span> ");
                }
                if let Some(lbl) = &comp.rule_label {
                    if let Some(rid) = comp
                        .rule_id
                        .as_deref()
                        .filter(|id| info.rule_details.contains_key(*id))
                    {
                        html.push_str("<button type=\"button\" class=\"mini-tag tag-clickable\" data-rule-id=\"");
                        html.push_str(&escape_html(rid));
                        html.push_str("\" data-matched=\"");
                        html.push_str(&escape_html(&comp.name));
                        html.push_str("\" title=\"");
                        html.push_str(&escape_html(t.tooltip_rule_detail));
                        html.push_str("\">");
                        html.push_str(&escape_html(lbl));
                        html.push_str(" <span class=\"info-dot\">ⓘ</span></button>");
                    } else {
                        html.push_str("<span class=\"mini-tag\">");
                        html.push_str(&escape_html(lbl));
                        html.push_str("</span>");
                    }
                }
                html.push_str("</td></tr>");
            }
            html.push_str("</tbody></table></details>");
        }
        html.push_str("</section>");
    }

    // 7. iOS 内嵌扩展 (PlugIns / Watch) 与 PrivacyInfo.xcprivacy 隐私清单
    if !info.embedded_extensions.is_empty() {
        html.push_str("<section class=\"card\"><details open><summary>");
        html.push_str(&format!("{} ({})", escape_html(t.embedded_ext_title), info.embedded_extensions.len()));
        html.push_str("</summary><table class=\"data-table\"><thead><tr><th>");
        html.push_str(&escape_html(t.col_name));
        html.push_str("</th><th>Bundle ID</th><th>");
        html.push_str(&escape_html(t.col_ext_point));
        html.push_str("</th></tr></thead><tbody>");
        for ext in &info.embedded_extensions {
            html.push_str("<tr><td>");
            html.push_str(&escape_html(&ext.name));
            html.push_str("</td><td><code>");
            html.push_str(&escape_html(ext.bundle_id.as_deref().unwrap_or("-")));
            html.push_str("</code></td><td><code>");
            html.push_str(&escape_html(ext.extension_point.as_deref().unwrap_or("-")));
            html.push_str("</code></td></tr>");
        }
        html.push_str("</tbody></table></details></section>");
    }

    if let Some(pm) = &info.privacy_manifest {
        html.push_str("<section class=\"card\"><details open><summary>");
        html.push_str(&format!("{} ({})", escape_html(t.privacy_manifest_title), pm.files_found.len()));
        html.push_str("</summary><table class=\"kv-table compact\">");
        if let Some(tr) = pm.tracking_enabled {
            let (txt, cls) = if tr {
                (t.tracking_true, "status-expiring")
            } else {
                (t.tracking_false, "status-valid")
            };
            html.push_str("<tr><th>NSPrivacyTracking</th><td><strong class=\"");
            html.push_str(cls);
            html.push_str("\">");
            html.push_str(&escape_html(txt));
            html.push_str("</strong></td></tr>");
        }
        if !pm.tracking_domains.is_empty() {
            push_tr_code(&mut html, t.tracking_domains, &pm.tracking_domains.join(", "));
        }
        if !pm.accessed_api_types.is_empty() {
            push_tr_code(&mut html, "Required Reason API", &pm.accessed_api_types.join("; "));
        }
        if !pm.collected_data_types.is_empty() {
            push_tr(&mut html, t.collected_data, &pm.collected_data_types.join(", "));
        }
        push_tr_code(&mut html, t.manifest_files, &pm.files_found.join(", "));
        html.push_str("</table></details></section>");
    }

    // iOS URL Schemes / 白名单 / 后台模式
    if !info.url_schemes.is_empty() || !info.query_schemes.is_empty() || !info.background_modes.is_empty() {
        let mut rows = Vec::new();
        if !info.url_schemes.is_empty() {
            rows.push(KeyValue {
                key: "URL Schemes".to_string(),
                value: info.url_schemes.join(", "),
            });
        }
        if !info.background_modes.is_empty() {
            rows.push(KeyValue {
                key: t.background_modes.to_string(),
                value: info.background_modes.join(", "),
            });
        }
        if !info.query_schemes.is_empty() {
            rows.push(KeyValue {
                key: format!("{} ({})", t.query_schemes, info.query_schemes.len()),
                value: info.query_schemes.join(", "),
            });
        }
        render_kv_section(&mut html, t.url_schemes_title, &rows, true);
    }

    // 8. AAB 模块 / 内嵌分包
    if !info.split_modules.is_empty() {
        render_list_section(&mut html, t.aab_modules, &info.split_modules, true);
    }
    if !info.split_apks.is_empty() {
        render_list_section(
            &mut html,
            &format!("{} ({})", t.split_apks, info.split_apks.len()),
            &info.split_apks,
            info.split_apks.len() <= 8,
        );
    }

    // 9. Apple Provisioning Profile
    if let Some(prov) = &info.provisioning {
        html.push_str("<section class=\"card\"><h2>Provisioning Profile</h2><table class=\"kv-table\">");
        if let Some(name) = &prov.profile_name {
            push_tr(&mut html, "Profile Name", name);
        }
        if let Some(uuid) = &prov.uuid {
            push_tr_code(&mut html, "UUID", uuid);
        }
        if let Some(pt) = &prov.profile_type {
            let platforms = if prov.platforms.is_empty() {
                pt.clone()
            } else {
                format!("{} · {pt}", prov.platforms.join(", "))
            };
            push_tr(&mut html, "Profile Type", &platforms);
        }
        if let Some(team) = &prov.team_name {
            let ids = if prov.team_ids.is_empty() {
                team.clone()
            } else {
                format!("{team} ({})", prov.team_ids.join(", "))
            };
            push_tr(&mut html, "Team", &ids);
        }
        if let Some(cd) = &prov.creation_date {
            push_tr(&mut html, "Creation Date", cd);
        }
        if let Some(ed) = &prov.expiration_date {
            let cls = status_class(prov.expire_status);
            html.push_str("<tr><th>Expiration Date</th><td><strong class=\"");
            html.push_str(cls);
            html.push_str("\">");
            html.push_str(&escape_html(ed));
            html.push_str("</strong></td></tr>");
        }
        html.push_str("</table>");

        if prov.provisions_all_devices {
            html.push_str("<div class=\"sub-line\">");
            html.push_str(&escape_html(t.provisions_all_devices));
            html.push_str("</div>");
        } else if !prov.provisioned_devices.is_empty() {
            let title = format!("Provisioned Devices ({})", prov.provisioned_devices.len());
            render_collapsible_list(
                &mut html,
                &title,
                &prov.provisioned_devices,
                prov.provisioned_devices.len() <= 6,
            );
        }
        html.push_str("</section>");
    }

    // 10. 签名与开发者证书
    if !info.certificates.is_empty() {
        html.push_str("<section class=\"card\"><h2>");
        html.push_str(&escape_html(t.certificates_title));
        html.push_str(" (");
        html.push_str(&info.certificates.len().to_string());
        html.push_str(")</h2>");
        for cert in &info.certificates {
            html.push_str("<div class=\"cert-box\">");
            html.push_str("<div class=\"cert-subject\">");
            html.push_str(&escape_html(&cert.subject));
            if let Some(scheme) = &cert.scheme {
                html.push_str(" <span class=\"mini-tag\">");
                html.push_str(&escape_html(scheme));
                html.push_str("</span>");
            }
            html.push_str("</div><table class=\"kv-table compact\">");
            if let Some(org) = &cert.organization {
                push_tr(&mut html, t.cert_org, org);
            }
            if let Some(issuer) = &cert.issuer {
                push_tr(&mut html, t.cert_issuer, issuer);
            }
            if let (Some(nb), Some(na)) = (&cert.not_before, &cert.not_after) {
                let cls = status_class(cert.expire_status.unwrap_or(ExpireStatus::Unknown));
                html.push_str("<tr><th>");
                html.push_str(&escape_html(t.cert_validity));
                html.push_str("</th><td>");
                html.push_str(&escape_html(nb));
                html.push_str(" → <span class=\"");
                html.push_str(cls);
                html.push_str("\">");
                html.push_str(&escape_html(na));
                html.push_str("</span></td></tr>");
            }
            if let Some(sha) = &cert.sha256 {
                push_tr_copyable(&mut html, "SHA-256", sha);
            }
            if let Some(sha1) = &cert.sha1 {
                push_tr_copyable(&mut html, "SHA-1", sha1);
            }
            if let Some(md5) = &cert.md5 {
                push_tr_copyable(&mut html, "MD5", md5);
            }
            html.push_str("</table></div>");
        }
        html.push_str("</section>");
    }

    // 11. iTunes Metadata / Entitlements / ATS / Extra
    if let Some(it) = &info.itunes_metadata {
        let mut rows = Vec::new();
        if let Some(v) = &it.item_id {
            rows.push(KeyValue { key: "iTunes ID".into(), value: v.clone() });
        }
        if let Some(v) = &it.item_name {
            rows.push(KeyValue { key: "Title".into(), value: v.clone() });
        }
        if let Some(v) = &it.genre {
            rows.push(KeyValue { key: "Genre".into(), value: v.clone() });
        }
        if let Some(v) = &it.release_date {
            rows.push(KeyValue { key: "Released".into(), value: v.clone() });
        }
        if let Some(v) = &it.apple_id {
            rows.push(KeyValue { key: "Apple ID".into(), value: v.clone() });
        }
        if let Some(v) = &it.purchase_date {
            rows.push(KeyValue { key: "Purchased".into(), value: v.clone() });
        }
        if let Some(v) = &it.price {
            rows.push(KeyValue { key: "Price".into(), value: v.clone() });
        }
        if !rows.is_empty() {
            render_kv_section(&mut html, "iTunes Metadata", &rows, true);
        }
    }

    if !info.entitlements.is_empty() {
        render_kv_section(
            &mut html,
            &format!("Entitlements ({})", info.entitlements.len()),
            &info.entitlements,
            info.entitlements.len() <= 8,
        );
    }

    if !info.transport_security.is_empty() {
        render_kv_section(&mut html, "App Transport Security", &info.transport_security, true);
    }

    if !info.extra_fields.is_empty() {
        render_kv_section(&mut html, t.extra_fields, &info.extra_fields, true);
    }

    // 12. 硬件特性与权限清单
    if !info.features_required.is_empty() {
        render_list_section(
            &mut html,
            &format!("{} ({})", t.features_required, info.features_required.len()),
            &info.features_required,
            info.features_required.len() <= 6,
        );
    }
    if !info.features_optional.is_empty() {
        render_list_section(
            &mut html,
            &format!("{} ({})", t.features_optional, info.features_optional.len()),
            &info.features_optional,
            false,
        );
    }
    if !info.permissions.is_empty() {
        render_permissions_section(&mut html, info, t);
    }

    // 13. 文件基础信息
    html.push_str("<section class=\"card\"><h2>");
    html.push_str(&escape_html(t.file_info_title));
    html.push_str("</h2><table class=\"kv-table compact\">");
    push_tr(&mut html, t.file_type, &info.kind_label);
    push_tr_code(&mut html, t.file_name, &info.file_name);
    push_tr(
        &mut html,
        t.file_size,
        &format!("{} ({} bytes)", info.file_size_human, info.file_size),
    );
    if let Some(sha) = &info.file_sha256 {
        push_tr_copyable(&mut html, "SHA-256", sha);
    }
    if let Some(m) = &info.modified_at {
        push_tr(&mut html, t.modified_at, m);
    }
    if !info.supported_locales.is_empty() {
        let preview = if info.supported_locales.len() > 16 {
            format!(
                "{} … {} {}",
                info.supported_locales[..16].join(", "),
                info.supported_locales.len(),
                t.locales_total
            )
        } else {
            info.supported_locales.join(", ")
        };
        push_tr(&mut html, t.supported_locales, &preview);
    }
    html.push_str("</table></section>");

    html.push_str("<footer class=\"footer\"><a class=\"footer-link\" href=\"https://github.com/lx8s8/applook\" target=\"_blank\" rel=\"noopener\">AppLook v");
    html.push_str(env!("CARGO_PKG_VERSION"));
    html.push_str("</a>");
    if let Some(rv) = &info.rules_version {
        html.push_str(" · ");
        html.push_str(&escape_html(rv));
    }
    html.push_str("</footer></main>");

    // 14. 离线库详情弹窗（仅在存在命中的规则详情时注入 JSON、本地化文案与交互脚本）
    if !info.rule_details.is_empty() {
        let json_raw = serde_json::to_string(&info.rule_details).unwrap_or_else(|_| "{}".to_string());
        let json_safe = json_raw.replace("</", "<\\/").replace("<!--", "<\\!--");
        let i18n_cfg = serde_json::json!({
            "preferZh": t.prefer_zh_desc,
            "teamPrefix": t.modal_team_prefix,
            "sourcePrefix": t.modal_source_prefix,
            "contribPrefix": t.modal_contrib_prefix,
            "noDesc": t.modal_no_desc,
            "copyLink": t.modal_copy_link,
            "copied": t.modal_copied,
        })
        .to_string()
        .replace("</", "<\\/");

        html.push_str(&render_rule_modal_html(t));
        html.push_str("<script id=\"applook-rule-data\" type=\"application/json\">");
        html.push_str(&json_safe);
        html.push_str("</script><script id=\"applook-rule-i18n\" type=\"application/json\">");
        html.push_str(&i18n_cfg);
        html.push_str("</script><script>");
        html.push_str(RULE_MODAL_JS);
        html.push_str("</script>");
    }

    // 15. 通用离线交互脚本（一键复制指纹/包名、表格与权限实时搜索过滤）
    html.push_str("<script>");
    html.push_str(COMMON_UI_JS);
    html.push_str("</script></body></html>");
    html
}

fn breakdown_segment_color(key: &str) -> &'static str {
    match key {
        "dex" => "#3b82f6",
        "native" => "#f59e0b",
        "resources" => "#10b981",
        "assets" => "#8b5cf6",
        "frameworks" => "#6366f1",
        "plugins" => "#ec4899",
        "binary" => "#ef4444",
        "mapping" => "#14b8a6",
        "splits" => "#0ea5e9",
        "localization" => "#a855f7",
        _ => "#64748b",
    }
}

fn push_tr_copyable(html: &mut String, k: &str, v: &str) {
    html.push_str("<tr><th>");
    html.push_str(&escape_html(k));
    html.push_str("</th><td class=\"copy-cell\"><code>");
    html.push_str(&escape_html(v));
    html.push_str("</code><button type=\"button\" class=\"copy-mini\" data-copy=\"");
    html.push_str(&escape_html(v));
    html.push_str("\" title=\"Copy\">📋</button></td></tr>");
}

fn render_permissions_section(html: &mut String, info: &PackageInfo, t: &Strings) {
    let details = &info.permission_details;
    let high_cnt = details.iter().filter(|p| p.risk == "high").count();
    let med_cnt = details.iter().filter(|p| p.risk == "medium").count();
    let open = info.permissions.len() <= 12 || high_cnt > 0;

    html.push_str("<section class=\"card\"><details");
    if open {
        html.push_str(" open");
    }
    html.push_str("><summary class=\"perm-summary\"><span>");
    html.push_str(&escape_html(&format!(
        "{} ({})",
        t.permissions_title,
        info.permissions.len()
    )));
    html.push_str("</span>");
    if high_cnt > 0 {
        let lbl = if t.prefer_zh_desc {
            format!("高危 {high_cnt}")
        } else {
            format!("High {high_cnt}")
        };
        html.push_str("<span class=\"risk-badge risk-high\">");
        html.push_str(&lbl);
        html.push_str("</span>");
    }
    if med_cnt > 0 {
        let lbl = if t.prefer_zh_desc {
            format!("中危 {med_cnt}")
        } else {
            format!("Medium {med_cnt}")
        };
        html.push_str("<span class=\"risk-badge risk-medium\">");
        html.push_str(&lbl);
        html.push_str("</span>");
    }
    html.push_str("</summary>");

    let perm_ph = if t.prefer_zh_desc {
        "搜索权限名称或用途说明…"
    } else {
        "Filter permissions..."
    };
    let only_sens_lbl = if t.prefer_zh_desc {
        "仅看敏感权限"
    } else {
        "Sensitive only"
    };
    html.push_str(&format!(
        "<div class=\"filter-bar\"><input type=\"search\" class=\"filter-input\" data-filter-scope=\"perms\" placeholder=\"{}\" aria-label=\"{}\"/>",
        escape_html(perm_ph),
        escape_html(perm_ph)
    ));
    if high_cnt + med_cnt > 0 {
        html.push_str(&format!(
            "<button type=\"button\" class=\"filter-toggle\" data-risk-toggle=\"perms\">{}</button>",
            only_sens_lbl
        ));
    }
    html.push_str("<span class=\"filter-count\" data-filter-count=\"perms\"></span></div>");

    html.push_str("<ul class=\"perm-list\" data-filter-list=\"perms\">");
    if !details.is_empty() {
        for p in details {
            let risk_cls = match p.risk.as_str() {
                "high" => "perm-high",
                "medium" => "perm-medium",
                _ => "perm-normal",
            };
            let badge = match p.risk.as_str() {
                "high" => Some(("risk-high", if t.prefer_zh_desc { "高危" } else { "HIGH" })),
                "medium" => Some(("risk-medium", if t.prefer_zh_desc { "中危" } else { "MED" })),
                _ => None,
            };
            let desc = if t.prefer_zh_desc {
                p.desc_zh.as_deref().or(p.desc_en.as_deref())
            } else {
                p.desc_en.as_deref().or(p.desc_zh.as_deref())
            };
            html.push_str(&format!(
                "<li class=\"perm-item {risk_cls}\" data-risk=\"{}\"><div class=\"perm-head\">",
                escape_html(&p.risk)
            ));
            if let Some((bcls, btxt)) = badge {
                html.push_str(&format!("<span class=\"risk-badge {bcls}\">{btxt}</span>"));
            }
            html.push_str("<code>");
            html.push_str(&escape_html(&p.name));
            html.push_str("</code></div>");
            if let Some(d) = desc {
                html.push_str("<div class=\"perm-desc\">");
                html.push_str(&escape_html(d));
                html.push_str("</div>");
            }
            html.push_str("</li>");
        }
    } else {
        for p in &info.permissions {
            html.push_str("<li class=\"perm-item perm-normal\" data-risk=\"normal\"><code>");
            html.push_str(&escape_html(p));
            html.push_str("</code></li>");
        }
    }
    html.push_str("</ul></details></section>");
}

fn category_badge_class(category: &str) -> &'static str {
    match category {
        "Packer" => "cat-packer",
        "Framework" => "cat-framework",
        "Push" => "cat-push",
        "Ads" => "cat-ads",
        "Analytics" => "cat-analytics",
        "Security" => "cat-security",
        "Payment" => "cat-payment",
        _ => "cat-sdk",
    }
}

fn push_grid_item(html: &mut String, label: &str, value: &str) {
    html.push_str("<div class=\"kv-item\"><span class=\"kv-label\">");
    html.push_str(&escape_html(label));
    html.push_str("</span><span class=\"kv-val\">");
    html.push_str(&escape_html(value));
    html.push_str("</span></div>");
}

fn push_pill(html: &mut String, text: &str, cls: &str) {
    html.push_str("<span class=\"pill ");
    html.push_str(cls);
    html.push_str("\">");
    html.push_str(&escape_html(text));
    html.push_str("</span>");
}

fn push_stat(html: &mut String, label: &str, val: usize) {
    html.push_str("<div class=\"stat\"><div class=\"stat-num\">");
    html.push_str(&val.to_string());
    html.push_str("</div><div class=\"stat-lbl\">");
    html.push_str(&escape_html(label));
    html.push_str("</div></div>");
}

fn push_tr(html: &mut String, k: &str, v: &str) {
    html.push_str("<tr><th>");
    html.push_str(&escape_html(k));
    html.push_str("</th><td>");
    html.push_str(&escape_html(v));
    html.push_str("</td></tr>");
}

fn push_tr_code(html: &mut String, k: &str, v: &str) {
    html.push_str("<tr><th>");
    html.push_str(&escape_html(k));
    html.push_str("</th><td><code>");
    html.push_str(&escape_html(v));
    html.push_str("</code></td></tr>");
}

fn render_kv_section(html: &mut String, title: &str, rows: &[KeyValue], open: bool) {
    html.push_str("<section class=\"card\"><details");
    if open {
        html.push_str(" open");
    }
    html.push_str("><summary>");
    html.push_str(&escape_html(title));
    html.push_str("</summary><table class=\"kv-table compact\">");
    for kv in rows {
        push_tr_code(html, &kv.key, &kv.value);
    }
    html.push_str("</table></details></section>");
}

fn render_list_section(html: &mut String, title: &str, items: &[String], open: bool) {
    html.push_str("<section class=\"card\">");
    render_collapsible_list(html, title, items, open);
    html.push_str("</section>");
}

fn render_collapsible_list(html: &mut String, title: &str, items: &[String], open: bool) {
    html.push_str("<details");
    if open {
        html.push_str(" open");
    }
    html.push_str("><summary>");
    html.push_str(&escape_html(title));
    html.push_str("</summary><ul class=\"mono-list\">");
    for item in items {
        html.push_str("<li><code>");
        html.push_str(&escape_html(item));
        html.push_str("</code></li>");
    }
    html.push_str("</ul></details>");
}

fn abi_sort_rank(abi: &str) -> (u8, String) {
    let rank = match abi {
        "arm64-v8a" | "arm64e" | "arm64" => 0,
        "armeabi-v7a" | "armeabi" => 1,
        "x86_64" => 2,
        "x86" => 3,
        "riscv64" => 4,
        "Framework" => 0,
        "Dylib" => 1,
        _ => 9,
    };
    (rank, abi.to_string())
}

fn status_class(status: ExpireStatus) -> &'static str {
    match status {
        ExpireStatus::Valid => "status-valid",
        ExpireStatus::Expiring => "status-expiring",
        ExpireStatus::Expired => "status-expired",
        ExpireStatus::Unknown => "",
    }
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

const DEFAULT_CSS: &str = r#"
:root {
  --bg: #f4f5f7;
  --card: #ffffff;
  --border: #e2e5ea;
  --text: #181a1f;
  --muted: #606774;
  --code-bg: #f0f2f6;
  --valid: #157f3d;
  --expiring: #b56500;
  --expired: #c62828;
  --alert-bg: #fff3e0;
  --alert-border: #ffb74d;
  --alert-text: #8c4600;
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #1c1d21;
    --card: #26282e;
    --border: #383b44;
    --text: #eef0f4;
    --muted: #9da4b2;
    --code-bg: #1e2026;
    --valid: #4ade80;
    --expiring: #fbbf24;
    --expired: #f87171;
    --alert-bg: #3b2a17;
    --alert-border: #8a5a18;
    --alert-text: #ffd599;
  }
}
* { box-sizing: border-box; }
html {
  color-scheme: light dark;
  background: var(--bg);
  scrollbar-gutter: stable;
}
body {
  margin: 0; padding: 14px 18px;
  background: var(--bg); color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  font-size: 13px; line-height: 1.5;
}
.container { max-width: 820px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }
.hero, .card {
  background: var(--card); border: 1px solid var(--border);
  border-radius: 12px; padding: 16px;
}
.hero { display: flex; gap: 18px; align-items: flex-start; }
.icon-wrap { flex: 0 0 auto; }
.app-icon {
  width: 84px; height: 84px; object-fit: contain;
  border-radius: 18px; box-shadow: 0 4px 12px rgba(0,0,0,0.18);
  background: rgba(128,128,128,0.08);
}
.icon-fallback {
  width: 84px; height: 84px; border-radius: 18px;
  display: flex; align-items: center; justify-content: center;
  font-weight: 700; font-size: 13px; color: #fff; letter-spacing: 0.5px;
}
.hero-meta { flex: 1 1 auto; min-width: 0; }
.title-row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
.app-title { margin: 0; font-size: 19px; font-weight: 700; word-break: break-word; }
.pkg-id {
  margin-top: 3px; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px; color: var(--muted); word-break: break-all;
}
.badge {
  display: inline-block; padding: 2px 8px; border-radius: 999px;
  font-size: 11px; font-weight: 700; color: #fff;
}
.badge-android { background: #2e8b57; }
.badge-apple { background: #2563eb; }
.badge-harmony { background: #4f46e5; }
.badge-windows { background: #0284c7; }
.badge-default { background: #64748b; }
.badge-warn { background: #d97706; }

.kv-grid {
  display: grid; grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
  gap: 8px 14px; margin-top: 12px;
}
.kv-item { display: flex; flex-direction: column; min-width: 0; }
.kv-label { font-size: 11px; color: var(--muted); }
.kv-val { font-weight: 500; word-break: break-word; }

.pills { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 12px; }
.pill {
  padding: 2px 8px; border-radius: 6px; font-size: 11px; font-weight: 600;
  background: var(--code-bg); border: 1px solid var(--border);
}
.pill-sig { color: var(--valid); }
.pill-tech { color: #3b82f6; }
.pill-danger { color: var(--expired); border-color: var(--expired); }

.card-head {
  display: flex; align-items: center; justify-content: space-between;
  gap: 8px; margin-bottom: 8px;
}
.card-head h2 { margin: 0 !important; }
.card-hint { font-size: 11px; color: var(--muted); font-weight: 500; }

.rule-grid { display: flex; flex-wrap: wrap; gap: 8px; }
.rule-chip {
  display: inline-flex; align-items: center; gap: 6px;
  background: var(--code-bg); border: 1px solid var(--border);
  border-radius: 8px; padding: 4px 9px; font-size: 12px;
  color: var(--text); font-family: inherit; text-align: left;
}
.rule-clickable {
  cursor: pointer; transition: border-color 0.15s ease, transform 0.12s ease, box-shadow 0.15s ease;
}
.rule-clickable:hover {
  border-color: #3b82f6; box-shadow: 0 2px 8px rgba(59,130,246,0.16); transform: translateY(-1px);
}
.rule-clickable:active { transform: translateY(0); }
.info-dot { font-size: 11px; color: #3b82f6; opacity: 0.85; font-weight: 600; }
.rule-cat {
  font-size: 10px; font-weight: 700; padding: 1px 6px; border-radius: 4px; color: #fff;
}
.cat-framework { background: #2563eb; }
.cat-packer { background: #dc2626; }
.cat-push { background: #7c3aed; }
.cat-ads { background: #d97706; }
.cat-analytics { background: #0891b2; }
.cat-security { background: #059669; }
.cat-payment { background: #0d9488; }
.cat-sdk { background: #4b5563; }
.rule-name { font-weight: 600; }
.rule-src { font-size: 11px; color: var(--muted); font-family: ui-monospace, Menlo, monospace; max-width: 240px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.alert {
  background: var(--alert-bg); border: 1px solid var(--alert-border); color: var(--alert-text);
  border-radius: 10px; padding: 10px 14px; font-weight: 500; display: flex; flex-direction: column; gap: 4px;
}

.card h2, .card summary {
  margin: 0 0 8px 0; font-size: 12px; font-weight: 700;
  text-transform: uppercase; letter-spacing: 0.6px; color: var(--muted);
}
.card details summary { cursor: pointer; user-select: none; margin-bottom: 0; }
.card details[open] summary { margin-bottom: 10px; }
.inner-details { margin-top: 12px; padding-top: 10px; border-top: 1px solid var(--border); }
.abi-tabs { display: flex; flex-direction: column; gap: 10px; }
.abi-radio { position: absolute; opacity: 0; pointer-events: none; width: 0; height: 0; }
.abi-tabbar {
  display: flex; flex-wrap: wrap; gap: 6px;
  padding: 5px; border-radius: 10px;
  background: var(--code-bg); border: 1px solid var(--border);
}
.abi-tab {
  display: inline-flex; align-items: center; gap: 6px;
  padding: 5px 10px; border-radius: 7px; border: 1px solid transparent;
  cursor: pointer; user-select: none; color: var(--muted);
  font-size: 12px; font-weight: 600; transition: background-color 0.12s ease, border-color 0.12s ease, color 0.12s ease;
}
.abi-tab:hover { color: var(--text); background: rgba(128,128,128,0.08); }
.abi-tab-name { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 11.5px; }
.abi-tab-cnt {
  font-size: 10.5px; font-weight: 700; padding: 0 6px; border-radius: 999px;
  background: rgba(128,128,128,0.16); color: var(--muted);
}
.abi-dot { width: 7px; height: 7px; border-radius: 50%; background: #64748b; flex: 0 0 auto; }
.abi-dot.abi-64 { background: #2563eb; }
.abi-dot.abi-32 { background: #d97706; }

.abi-panel { display: none; }
.abi-group {
  border: 1px solid var(--border); border-radius: 9px; overflow: hidden;
  background: var(--code-bg);
}
.abi-panel-bar {
  display: flex; align-items: center; flex-wrap: wrap; gap: 8px;
  padding: 8px 10px; border-bottom: 1px solid var(--border);
  font-size: 12px; color: var(--text); background: var(--code-bg);
}
.abi-group .data-table { background: var(--card); }
.abi-badge {
  display: inline-block; padding: 2px 8px; border-radius: 6px;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 11.5px; font-weight: 700; color: #fff; background: #475569;
}
.abi-64 { background: #2563eb; }
.abi-32 { background: #d97706; }
.abi-meta { font-size: 11.5px; color: var(--muted); font-weight: 500; }

.stat-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
.stat { background: var(--code-bg); border-radius: 8px; padding: 8px; text-align: center; }
.stat-num { font-size: 16px; font-weight: 700; }
.stat-lbl { font-size: 11px; color: var(--muted); }
.sub-line { margin-top: 8px; font-size: 12px; word-break: break-all; }

.kv-table, .data-table { width: 100%; border-collapse: collapse; font-size: 12px; }
.kv-table th, .kv-table td, .data-table th, .data-table td {
  text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--border); vertical-align: top;
}
.kv-table tr:last-child th, .kv-table tr:last-child td,
.data-table tr:last-child td { border-bottom: none; }
.kv-table th { width: 155px; color: var(--muted); font-weight: 600; white-space: nowrap; }
.kv-table td { word-break: break-all; }
.kv-table.compact th, .kv-table.compact td { padding: 4px 6px; }
.data-table thead th { color: var(--muted); font-size: 11px; font-weight: 700; background: var(--code-bg); }
.data-table td { word-break: break-all; }

.mini-tag {
  display: inline-block; padding: 1px 6px; border-radius: 4px;
  font-size: 10.5px; font-weight: 600; background: var(--code-bg); border: 1px solid var(--border);
  color: var(--text); font-family: inherit;
}
.tag-clickable {
  cursor: pointer; transition: border-color 0.15s ease, background-color 0.15s ease;
}
.tag-clickable:hover {
  border-color: #3b82f6; background: rgba(59,130,246,0.12);
}
.tag-warn { color: var(--expiring); border-color: var(--expiring); }
.muted-text { color: var(--muted); }

/* 离线库详情弹窗（毛玻璃质感，自适应深浅色） */
.ld-backdrop {
  position: fixed; inset: 0; z-index: 9999;
  background: rgba(15, 18, 26, 0.52);
  backdrop-filter: blur(4px); -webkit-backdrop-filter: blur(4px);
  display: none; align-items: center; justify-content: center; padding: 18px;
}
.ld-backdrop.open { display: flex; }
.ld-modal {
  width: 100%; max-width: 540px; max-height: 82vh; overflow-y: auto;
  background: var(--card); color: var(--text);
  border: 1px solid var(--border); border-radius: 14px;
  box-shadow: 0 18px 44px rgba(0, 0, 0, 0.36);
  padding: 18px 20px; display: flex; flex-direction: column; gap: 12px;
}
.ld-header { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
.ld-title-wrap { display: flex; flex-direction: column; gap: 5px; min-width: 0; }
.ld-title-row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
.ld-title { margin: 0; font-size: 17px; font-weight: 700; word-break: break-word; }
.ld-meta { font-size: 12px; color: var(--muted); display: flex; flex-wrap: wrap; gap: 8px; }
.ld-close {
  border: 1px solid var(--border); background: var(--code-bg); color: var(--muted);
  border-radius: 8px; width: 28px; height: 28px; cursor: pointer; font-size: 14px;
  display: inline-flex; align-items: center; justify-content: center; flex: 0 0 auto;
}
.ld-close:hover { color: var(--text); border-color: #3b82f6; }
.ld-lang-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.ld-section-lbl { font-size: 11px; font-weight: 700; color: var(--muted); text-transform: uppercase; letter-spacing: 0.5px; }
.ld-lang-tabs { display: inline-flex; gap: 4px; background: var(--code-bg); padding: 2px; border-radius: 7px; border: 1px solid var(--border); }
.ld-lang-btn {
  border: none; background: transparent; color: var(--muted); font-size: 11px; font-weight: 600;
  padding: 2px 8px; border-radius: 5px; cursor: pointer; font-family: inherit;
}
.ld-lang-btn.active { background: var(--card); color: var(--text); box-shadow: 0 1px 3px rgba(0,0,0,0.12); }
.ld-desc {
  margin: 0; font-size: 13px; line-height: 1.65; white-space: pre-wrap; word-break: break-word;
  background: var(--code-bg); border: 1px solid var(--border); border-radius: 10px; padding: 11px 13px;
}
.ld-sources { display: flex; flex-wrap: wrap; gap: 5px; }
.ld-src-pill {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 11px; padding: 2px 7px; border-radius: 5px;
  background: var(--code-bg); border: 1px solid var(--border); word-break: break-all;
}
.ld-src-pill.current { border-color: #3b82f6; color: #3b82f6; font-weight: 600; }
.ld-footer {
  display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px;
  padding-top: 10px; border-top: 1px solid var(--border);
}
.ld-link-group { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; min-width: 0; }
.ld-link {
  color: #3b82f6; text-decoration: none; font-size: 12px; font-weight: 600;
  word-break: break-all;
}
.ld-link:hover { text-decoration: underline; }
.ld-copy-btn {
  border: 1px solid var(--border); background: var(--code-bg); color: var(--text);
  border-radius: 6px; padding: 3px 9px; font-size: 11px; font-weight: 600; cursor: pointer; font-family: inherit;
}
.ld-copy-btn:hover { border-color: #3b82f6; }
.ld-contrib { font-size: 11px; color: var(--muted); }

.cert-box { padding: 10px; border-radius: 8px; background: var(--code-bg); margin-bottom: 8px; }
.cert-box:last-child { margin-bottom: 0; }
.cert-subject { font-weight: 700; margin-bottom: 6px; word-break: break-word; }

code { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 11.5px; }
.mono-list {
  margin: 0; padding-left: 18px; max-height: 280px; overflow-y: auto;
  display: flex; flex-direction: column; gap: 3px;
}
.code-block {
  margin: 0; padding: 10px; background: var(--code-bg); border-radius: 8px;
  white-space: pre-wrap; word-break: break-word; font-size: 12px;
}
.desc { margin: 0; white-space: pre-wrap; }
.status-valid { color: var(--valid); }
.status-expiring { color: var(--expiring); }
.status-expired { color: var(--expired); }
.footer { text-align: center; font-size: 11px; color: var(--muted); padding: 4px 0 8px; }
.footer-link { color: inherit; text-decoration: none; }
.footer-link:hover { text-decoration: underline; }

/* 体积构成条（GitHub Language-Bar 风格） */
.size-bar {
  display: flex; width: 100%; height: 10px; border-radius: 999px; overflow: hidden;
  background: var(--code-bg); border: 1px solid var(--border); gap: 1px;
}
.size-seg { height: 100%; min-width: 2px; transition: opacity 0.15s ease; }
.size-seg:hover { opacity: 0.85; }
.size-legend { display: flex; flex-wrap: wrap; gap: 8px 14px; margin-top: 9px; font-size: 11.5px; }
.size-item { display: inline-flex; align-items: center; gap: 5px; }
.size-dot { width: 8px; height: 8px; border-radius: 50%; flex: 0 0 auto; }
.size-lbl { font-weight: 600; color: var(--text); }
.size-val { color: var(--muted); font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 11px; }

/* 复制按钮与包名行 */
.pkg-id-row { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.copy-cell { display: flex; align-items: flex-start; justify-content: space-between; gap: 6px; }
.copy-mini {
  border: 1px solid var(--border); background: var(--code-bg); color: var(--muted);
  border-radius: 5px; padding: 1px 6px; font-size: 11px; cursor: pointer; flex: 0 0 auto;
  transition: border-color 0.14s ease, color 0.14s ease;
}
.copy-mini:hover { border-color: #3b82f6; color: var(--text); }
.copy-mini.copied { border-color: var(--valid); color: var(--valid); }

/* 离线搜索过滤栏 */
.filter-bar { display: flex; align-items: center; gap: 8px; margin-bottom: 8px; flex-wrap: wrap; }
.filter-input {
  flex: 1 1 180px; min-width: 140px; padding: 5px 10px; border-radius: 7px;
  border: 1px solid var(--border); background: var(--code-bg); color: var(--text);
  font-size: 12px; font-family: inherit; outline: none;
}
.filter-input:focus { border-color: #3b82f6; }
.filter-toggle {
  border: 1px solid var(--border); background: var(--code-bg); color: var(--muted);
  border-radius: 7px; padding: 4px 9px; font-size: 11.5px; font-weight: 600; cursor: pointer;
}
.filter-toggle.active { border-color: #ef4444; color: #ef4444; background: rgba(239,68,68,0.1); }
.filter-count { font-size: 11px; color: var(--muted); white-space: nowrap; }

/* 权限风险分级列表 */
.perm-summary { display: flex; align-items: center; gap: 7px; flex-wrap: wrap; }
.risk-badge {
  display: inline-block; padding: 1px 6px; border-radius: 4px;
  font-size: 10.5px; font-weight: 700; letter-spacing: 0.2px;
}
.risk-high { background: rgba(239,68,68,0.15); color: #ef4444; border: 1px solid rgba(239,68,68,0.35); }
.risk-medium { background: rgba(245,158,11,0.15); color: #d97706; border: 1px solid rgba(245,158,11,0.35); }
.perm-list {
  list-style: none; margin: 0; padding: 0; max-height: 320px; overflow-y: auto;
  display: flex; flex-direction: column; gap: 5px;
}
.perm-item {
  padding: 6px 8px; border-radius: 7px; background: var(--code-bg);
  border: 1px solid var(--border); display: flex; flex-direction: column; gap: 2px;
}
.perm-high { border-left: 3px solid #ef4444; }
.perm-medium { border-left: 3px solid #f59e0b; }
.perm-head { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; word-break: break-all; }
.perm-desc { font-size: 11.5px; color: var(--muted); }
"#;

const COMMON_UI_JS: &str = r#"
(function() {
  function copyText(text, btn) {
    var done = function() {
      var prev = btn.textContent;
      btn.textContent = '✓';
      btn.classList.add('copied');
      setTimeout(function() { btn.textContent = prev; btn.classList.remove('copied'); }, 1200);
    };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done).catch(function() { fbCopy(text, done); });
    } else {
      fbCopy(text, done);
    }
  }
  function fbCopy(text, done) {
    var ta = document.createElement('textarea');
    ta.value = text; ta.style.position = 'fixed'; ta.style.opacity = '0';
    document.body.appendChild(ta); ta.select();
    try { document.execCommand('copy'); done(); } catch (e) {}
    document.body.removeChild(ta);
  }
  document.addEventListener('click', function(ev) {
    var cbtn = ev.target && ev.target.closest ? ev.target.closest('[data-copy]') : null;
    if (cbtn) {
      ev.preventDefault();
      copyText(cbtn.getAttribute('data-copy') || '', cbtn);
      return;
    }
    var rbtn = ev.target && ev.target.closest ? ev.target.closest('[data-risk-toggle]') : null;
    if (rbtn) {
      rbtn.classList.toggle('active');
      applyFilter(rbtn.getAttribute('data-risk-toggle'));
    }
  });
  function applyFilter(scope) {
    var inp = document.querySelector('input[data-filter-scope="' + scope + '"]');
    var q = inp ? inp.value.trim().toLowerCase() : '';
    var toggle = document.querySelector('[data-risk-toggle="' + scope + '"]');
    var onlySens = !!(toggle && toggle.classList.contains('active'));
    var container = document.querySelector('[data-filter-list="' + scope + '"]');
    if (!container) return;
    var items = container.tagName === 'UL'
      ? container.querySelectorAll('li')
      : container.querySelectorAll('tbody tr');
    var shown = 0;
    for (var i = 0; i < items.length; i++) {
      var el = items[i];
      var txt = (el.textContent || '').toLowerCase();
      var risk = el.getAttribute('data-risk') || '';
      var ok = (!q || txt.indexOf(q) !== -1) && (!onlySens || risk === 'high' || risk === 'medium');
      el.style.display = ok ? '' : 'none';
      if (ok) shown++;
    }
    var cnt = document.querySelector('[data-filter-count="' + scope + '"]');
    if (cnt) {
      cnt.textContent = (q || onlySens) ? (shown + ' / ' + items.length) : '';
    }
  }
  var inputs = document.querySelectorAll('input[data-filter-scope]');
  for (var i = 0; i < inputs.length; i++) {
    inputs[i].addEventListener('input', function(ev) {
      applyFilter(ev.target.getAttribute('data-filter-scope'));
    });
  }
})();
"#;

fn render_rule_modal_html(t: &Strings) -> String {
    format!(
        r##"<div id="ld-backdrop" class="ld-backdrop" role="dialog" aria-modal="true" aria-labelledby="ld-title">
  <div class="ld-modal" id="ld-modal">
    <div class="ld-header">
      <div class="ld-title-wrap">
        <div class="ld-title-row">
          <span id="ld-cat" class="rule-cat cat-sdk">SDK</span>
          <h3 id="ld-title" class="ld-title"></h3>
        </div>
        <div id="ld-meta" class="ld-meta"></div>
      </div>
      <button type="button" id="ld-close" class="ld-close" aria-label="{close}">✕</button>
    </div>
    <div>
      <div class="ld-lang-row">
        <span class="ld-section-lbl">{desc_title}</span>
        <div id="ld-lang-tabs" class="ld-lang-tabs" style="display:none;">
          <button type="button" class="ld-lang-btn active" data-lang="zh">中文</button>
          <button type="button" class="ld-lang-btn" data-lang="en">EN</button>
        </div>
      </div>
      <p id="ld-desc" class="ld-desc"></p>
    </div>
    <div id="ld-sources-wrap" style="display:none;">
      <div class="ld-section-lbl" style="margin-bottom:6px;">{matched_title}</div>
      <div id="ld-sources" class="ld-sources"></div>
    </div>
    <div id="ld-contrib" class="ld-contrib" style="display:none;"></div>
    <div id="ld-footer" class="ld-footer" style="display:none;">
      <div class="ld-link-group">
        <a id="ld-link" class="ld-link" href="#" target="_blank" rel="noopener noreferrer"></a>
        <button type="button" id="ld-copy" class="ld-copy-btn">{copy_link}</button>
      </div>
    </div>
  </div>
</div>"##,
        close = escape_html(t.modal_close),
        desc_title = escape_html(t.modal_desc_title),
        matched_title = escape_html(t.modal_matched_title),
        copy_link = escape_html(t.modal_copy_link),
    )
}

const RULE_MODAL_JS: &str = r#"
(function() {
  var dataEl = document.getElementById('applook-rule-data');
  if (!dataEl) return;
  var rules = {};
  try { rules = JSON.parse(dataEl.textContent || '{}'); } catch (e) { return; }
  var i18nEl = document.getElementById('applook-rule-i18n');
  var cfg = {
    preferZh: false,
    teamPrefix: 'Developer: ',
    sourcePrefix: 'Ruleset: ',
    contribPrefix: 'Contributors: ',
    noDesc: 'No detailed description available upstream.',
    copyLink: 'Copy Link',
    copied: 'Copied ✓'
  };
  if (i18nEl) {
    try {
      var parsed = JSON.parse(i18nEl.textContent || '{}');
      for (var k in parsed) { if (Object.prototype.hasOwnProperty.call(parsed, k)) cfg[k] = parsed[k]; }
    } catch (e) {}
  }

  var backdrop = document.getElementById('ld-backdrop');
  var titleEl = document.getElementById('ld-title');
  var catEl = document.getElementById('ld-cat');
  var metaEl = document.getElementById('ld-meta');
  var descEl = document.getElementById('ld-desc');
  var langTabs = document.getElementById('ld-lang-tabs');
  var sourcesWrap = document.getElementById('ld-sources-wrap');
  var sourcesEl = document.getElementById('ld-sources');
  var contribEl = document.getElementById('ld-contrib');
  var footerEl = document.getElementById('ld-footer');
  var linkEl = document.getElementById('ld-link');
  var copyBtn = document.getElementById('ld-copy');
  var closeBtn = document.getElementById('ld-close');

  var currentRule = null;
  var currentLang = cfg.preferZh ? 'zh' : 'en';

  var catClassMap = {
    Packer: 'cat-packer', Framework: 'cat-framework', Push: 'cat-push',
    Ads: 'cat-ads', Analytics: 'cat-analytics', Security: 'cat-security',
    Payment: 'cat-payment', SDK: 'cat-sdk'
  };

  function updateDesc() {
    if (!currentRule) return;
    var text = currentLang === 'en'
      ? (currentRule.description_en || currentRule.description_zh)
      : (currentRule.description_zh || currentRule.description_en);
    descEl.textContent = text || cfg.noDesc;
    var btns = langTabs.querySelectorAll('.ld-lang-btn');
    for (var i = 0; i < btns.length; i++) {
      btns[i].classList.toggle('active', btns[i].getAttribute('data-lang') === currentLang);
    }
  }

  function openRule(id, matchedSource) {
    var r = rules[id];
    if (!r) return;
    currentRule = r;
    titleEl.textContent = r.label || id;
    catEl.textContent = r.category || 'SDK';
    catEl.className = 'rule-cat ' + (catClassMap[r.category] || 'cat-sdk');

    var metas = [];
    if (r.dev_team) metas.push(cfg.teamPrefix + r.dev_team);
    if (r.rule_source) metas.push(cfg.sourcePrefix + r.rule_source);
    metaEl.textContent = metas.join('  ·  ');

    var hasZh = !!(r.description_zh && r.description_zh.trim());
    var hasEn = !!(r.description_en && r.description_en.trim());
    if (cfg.preferZh) {
      currentLang = hasZh ? 'zh' : 'en';
    } else {
      currentLang = hasEn ? 'en' : 'zh';
    }
    langTabs.style.display = (hasZh && hasEn) ? 'inline-flex' : 'none';
    updateDesc();

    sourcesEl.innerHTML = '';
    var list = Array.isArray(r.matched_sources) ? r.matched_sources.slice() : [];
    if (matchedSource && list.indexOf(matchedSource) === -1) list.unshift(matchedSource);
    if (list.length > 0) {
      sourcesWrap.style.display = 'block';
      for (var i = 0; i < list.length; i++) {
        var sp = document.createElement('span');
        sp.className = 'ld-src-pill' + (list[i] === matchedSource ? ' current' : '');
        sp.textContent = list[i];
        sourcesEl.appendChild(sp);
      }
    } else {
      sourcesWrap.style.display = 'none';
    }

    if (Array.isArray(r.contributors) && r.contributors.length > 0) {
      contribEl.style.display = 'block';
      contribEl.textContent = cfg.contribPrefix + r.contributors.join(', ');
    } else {
      contribEl.style.display = 'none';
    }

    if (r.source_link && /^https?:\/\//i.test(r.source_link)) {
      footerEl.style.display = 'flex';
      linkEl.href = r.source_link;
      linkEl.textContent = '🔗 ' + r.source_link;
      copyBtn.textContent = cfg.copyLink;
    } else {
      footerEl.style.display = 'none';
    }

    backdrop.classList.add('open');
  }

  function closeModal() {
    backdrop.classList.remove('open');
    currentRule = null;
  }

  document.addEventListener('click', function(ev) {
    var target = ev.target && ev.target.closest ? ev.target.closest('[data-rule-id]') : null;
    if (target) {
      ev.preventDefault();
      openRule(target.getAttribute('data-rule-id'), target.getAttribute('data-matched') || '');
      return;
    }
    var langBtn = ev.target && ev.target.closest ? ev.target.closest('.ld-lang-btn') : null;
    if (langBtn) {
      currentLang = langBtn.getAttribute('data-lang') || 'en';
      updateDesc();
    }
  });

  closeBtn.addEventListener('click', closeModal);
  backdrop.addEventListener('click', function(ev) {
    if (ev.target === backdrop) closeModal();
  });
  document.addEventListener('keydown', function(ev) {
    if (ev.key === 'Escape' && backdrop.classList.contains('open')) {
      ev.preventDefault();
      ev.stopPropagation();
      closeModal();
    }
  });

  copyBtn.addEventListener('click', function() {
    if (!currentRule || !currentRule.source_link) return;
    var url = currentRule.source_link;
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(url).then(function() {
        copyBtn.textContent = cfg.copied;
      }).catch(function() {
        fallbackCopy(url);
      });
    } else {
      fallbackCopy(url);
    }
  });

  function fallbackCopy(text) {
    var ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    try {
      document.execCommand('copy');
      copyBtn.textContent = cfg.copied;
    } catch (e) {}
    document.body.removeChild(ta);
  }
})();
"#;
