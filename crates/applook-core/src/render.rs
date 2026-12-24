//! 自适应深浅色 HTML 预览生成器（融合 QLAppBundle + LibChecker + BinaryExplorer 视觉布局，100% 离线交互弹窗）

use crate::model::{ExpireStatus, KeyValue, PackageInfo};

/// 将 PackageInfo 渲染为独立完整的 HTML 文档
pub fn render_package_html(info: &PackageInfo, custom_css: Option<&str>) -> String {
    let mut html = String::with_capacity(24 * 1024);

    html.push_str("<!DOCTYPE html><html lang=\"zh-CN\"><head><meta charset=\"UTF-8\">");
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
        html.push_str("<div class=\"pkg-id\">");
        html.push_str(&escape_html(pkg));
        html.push_str("</div>");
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
        push_grid_item(&mut html, "版本", &v);
    }
    push_grid_item(&mut html, "大小", &info.file_size_human);
    if let Some(min) = &info.min_os {
        push_grid_item(&mut html, "最低系统", min);
    }
    if let Some(target) = &info.target_os {
        push_grid_item(&mut html, "目标系统", target);
    }
    if let Some(sdk) = &info.compile_sdk {
        push_grid_item(&mut html, "编译 SDK", sdk);
    }
    if let Some(pub_name) = &info.publisher {
        push_grid_item(&mut html, "发布者 / 团队", pub_name);
    }
    if let Some(ext) = &info.extension_type {
        push_grid_item(&mut html, "扩展点类型", ext);
    }
    if let Some(p16) = &info.page_16kb_summary {
        push_grid_item(&mut html, "16KB 页对齐", p16);
    }
    if info.dex_count > 0 {
        push_grid_item(&mut html, "DEX 数量", &format!("{} 个", info.dex_count));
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

    // 3. 识别出的 SDK / 框架 / 加固特征（LibChecker 风格可点击规则卡片）
    if !info.detected_rules.is_empty() {
        let has_any_detail = info
            .detected_rules
            .iter()
            .any(|r| r.rule_id.as_deref().is_some_and(|id| info.rule_details.contains_key(id)));
        html.push_str("<section class=\"card\"><div class=\"card-head\"><h2>识别框架 / SDK / 特征 (");
        html.push_str(&info.detected_rules.len().to_string());
        html.push_str(")</h2>");
        if has_any_detail {
            html.push_str("<span class=\"card-hint\">点击条目查看库详情</span>");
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
                html.push_str("\" title=\"点击查看 ");
                html.push_str(&escape_html(&rule.name));
                html.push_str(" 详细信息\">");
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
        html.push_str("<section class=\"card\"><h2>简介</h2><p class=\"desc\">");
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
        html.push_str("<section class=\"card\"><h2>Mach-O 二进制体检</h2><table class=\"kv-table compact\">");
        push_tr_code(&mut html, "可执行文件", &m.executable_name);
        if !m.architectures.is_empty() {
            push_tr(&mut html, "真实架构切片", &m.architectures.join(", "));
        }
        if let Some(enc) = m.encrypted {
            let (txt, cls) = if enc {
                ("FairPlay 已加密 (App Store)", "status-expiring")
            } else {
                ("未加密 / 已砸壳 (Decrypted)", "status-valid")
            };
            html.push_str("<tr><th>加密状态</th><td><strong class=\"");
            html.push_str(cls);
            html.push_str("\">");
            html.push_str(txt);
            html.push_str("</strong></td></tr>");
        }
        if let Some(pie) = m.pie {
            let (txt, cls) = if pie {
                ("已启用 (ASLR 安全)", "status-valid")
            } else {
                ("未启用", "status-expired")
            };
            html.push_str("<tr><th>PIE 保护</th><td><span class=\"");
            html.push_str(cls);
            html.push_str("\">");
            html.push_str(txt);
            html.push_str("</span></td></tr>");
        }
        let runtime = match (m.uses_swift, m.uses_objc) {
            (true, true) => "Swift + Objective-C",
            (true, false) => "Swift",
            (false, true) => "Objective-C",
            (false, false) => "Native / C++",
        };
        push_tr(&mut html, "运行时", runtime);
        if !m.rpaths.is_empty() {
            push_tr_code(&mut html, "RPATH", &m.rpaths.join(", "));
        }
        html.push_str("</table>");

        if !m.linked_dylibs.is_empty() {
            let title = format!("动态链接库 Load Commands ({})", m.linked_dylibs.len());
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
                "原生库 Native Libraries（共 {} 个 · {} 种架构）",
                info.native_libs.len(),
                groups.len()
            )
        } else {
            format!(
                "内嵌 Frameworks & Dylibs（共 {} 个 · {} 类）",
                info.native_libs.len(),
                groups.len()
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
                "<label class=\"abi-tab\" for=\"abi-tab-{idx}\" role=\"tab\" title=\"切换到 {} ({} 个库 · {})\">",
                escape_html(abi),
                libs.len(),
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

        // 各架构对应的内容面板（同一时间仅显示当前选中的 1 个架构）
        html.push_str("<div class=\"abi-panels\">");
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
                "<span class=\"abi-meta\">{} 个库 · 共 {}</span>",
                libs.len(),
                escape_html(&group_size_str)
            ));
            if is_android && total_16k_checked > 0 {
                let (cls, txt) = if total_16k_ok == total_16k_checked {
                    ("status-valid", format!("16KB 对齐 {total_16k_ok}/{total_16k_checked} ✓"))
                } else {
                    ("status-expiring", format!("16KB 对齐 {total_16k_ok}/{total_16k_checked}"))
                };
                html.push_str("<span class=\"abi-meta ");
                html.push_str(cls);
                html.push_str("\">· ");
                html.push_str(&txt);
                html.push_str("</span>");
            }
            html.push_str("</div>");

            html.push_str("<table class=\"data-table\"><thead><tr>");
            html.push_str("<th>库名</th><th>大小</th>");
            if is_android {
                html.push_str("<th>ELF / 16KB 对齐</th>");
            }
            html.push_str("<th>SDK 识别</th></tr></thead><tbody>");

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
                        html.push_str("\" title=\"点击查看库详情\">");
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
                    "<div class=\"sub-line muted-text\" style=\"padding:6px 8px;\">当前架构已展示体积最大的前 150 项，共 {} 项</div>",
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
        html.push_str("<section class=\"card\"><h2>Android 组件与清单安全</h2>");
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
            html.push_str("<div class=\"sub-line\"><strong>清单标志:</strong> <code>");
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
                "组件明细（已收录 {} 项，其中 exported=true 共 {} 项）",
                info.components.len(),
                exported_cnt
            ));
            html.push_str("</summary><table class=\"data-table\"><thead><tr><th>类型</th><th>类名</th><th>状态 / SDK</th></tr></thead><tbody>");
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
                        html.push_str("\" title=\"点击查看库详情\">");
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
        html.push_str(&format!("内嵌扩展 / Watch 应用 ({})", info.embedded_extensions.len()));
        html.push_str("</summary><table class=\"data-table\"><thead><tr><th>名称</th><th>Bundle ID</th><th>扩展点类型</th></tr></thead><tbody>");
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
        html.push_str(&format!("iOS 隐私清单 PrivacyInfo.xcprivacy ({})", pm.files_found.len()));
        html.push_str("</summary><table class=\"kv-table compact\">");
        if let Some(tr) = pm.tracking_enabled {
            let (txt, cls) = if tr {
                ("true（已声明跨应用追踪）", "status-expiring")
            } else {
                ("false（不追踪）", "status-valid")
            };
            html.push_str("<tr><th>NSPrivacyTracking</th><td><strong class=\"");
            html.push_str(cls);
            html.push_str("\">");
            html.push_str(txt);
            html.push_str("</strong></td></tr>");
        }
        if !pm.tracking_domains.is_empty() {
            push_tr_code(&mut html, "追踪域名", &pm.tracking_domains.join(", "));
        }
        if !pm.accessed_api_types.is_empty() {
            push_tr_code(&mut html, "Required Reason API", &pm.accessed_api_types.join("; "));
        }
        if !pm.collected_data_types.is_empty() {
            push_tr(&mut html, "收集数据类型", &pm.collected_data_types.join(", "));
        }
        push_tr_code(&mut html, "清单文件", &pm.files_found.join(", "));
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
                key: "后台模式".to_string(),
                value: info.background_modes.join(", "),
            });
        }
        if !info.query_schemes.is_empty() {
            rows.push(KeyValue {
                key: format!("查询白名单 ({})", info.query_schemes.len()),
                value: info.query_schemes.join(", "),
            });
        }
        render_kv_section(&mut html, "URL Schemes 与后台能力", &rows, true);
    }

    // 8. AAB 模块 / 内嵌分包
    if !info.split_modules.is_empty() {
        render_list_section(&mut html, "AAB 模块列表", &info.split_modules, true);
    }
    if !info.split_apks.is_empty() {
        render_list_section(
            &mut html,
            &format!("内嵌分包文件 ({})", info.split_apks.len()),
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
            html.push_str("<div class=\"sub-line\">允许安装到任意企业设备 (ProvisionsAllDevices = true)</div>");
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
        html.push_str("<section class=\"card\"><h2>签名证书 (");
        html.push_str(&info.certificates.len().to_string());
        html.push_str(")</h2>");
        for cert in &info.certificates {
            html.push_str("<div class=\"cert-box\">");
            html.push_str("<div class=\"cert-subject\">");
            html.push_str(&escape_html(&cert.subject));
            html.push_str("</div><table class=\"kv-table compact\">");
            if let Some(org) = &cert.organization {
                push_tr(&mut html, "组织", org);
            }
            if let Some(issuer) = &cert.issuer {
                push_tr(&mut html, "颁发者", issuer);
            }
            if let (Some(nb), Some(na)) = (&cert.not_before, &cert.not_after) {
                let cls = status_class(cert.expire_status.unwrap_or(ExpireStatus::Unknown));
                html.push_str("<tr><th>有效期</th><td>");
                html.push_str(&escape_html(nb));
                html.push_str(" → <span class=\"");
                html.push_str(cls);
                html.push_str("\">");
                html.push_str(&escape_html(na));
                html.push_str("</span></td></tr>");
            }
            if let Some(sha) = &cert.sha256 {
                push_tr_code(&mut html, "SHA-256", sha);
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
        render_kv_section(&mut html, "附加属性", &info.extra_fields, true);
    }

    // 12. 硬件特性与权限清单
    if !info.features_required.is_empty() {
        render_list_section(
            &mut html,
            &format!("必需特性 ({})", info.features_required.len()),
            &info.features_required,
            info.features_required.len() <= 6,
        );
    }
    if !info.features_optional.is_empty() {
        render_list_section(
            &mut html,
            &format!("可选特性 ({})", info.features_optional.len()),
            &info.features_optional,
            false,
        );
    }
    if !info.permissions.is_empty() {
        render_list_section(
            &mut html,
            &format!("权限清单 ({})", info.permissions.len()),
            &info.permissions,
            info.permissions.len() <= 10,
        );
    }

    // 13. 文件基础信息
    html.push_str("<section class=\"card\"><h2>文件信息</h2><table class=\"kv-table compact\">");
    push_tr(&mut html, "类型", &info.kind_label);
    push_tr_code(&mut html, "文件名", &info.file_name);
    push_tr(
        &mut html,
        "文件大小",
        &format!("{} ({} bytes)", info.file_size_human, info.file_size),
    );
    if let Some(m) = &info.modified_at {
        push_tr(&mut html, "修改时间", m);
    }
    if !info.supported_locales.is_empty() {
        let preview = if info.supported_locales.len() > 16 {
            format!(
                "{} … 共 {} 种语言",
                info.supported_locales[..16].join(", "),
                info.supported_locales.len()
            )
        } else {
            info.supported_locales.join(", ")
        };
        push_tr(&mut html, "支持语言", &preview);
    }
    html.push_str("</table></section>");

    html.push_str("<footer class=\"footer\">AppLook v");
    html.push_str(env!("CARGO_PKG_VERSION"));
    html.push_str(" · Cross-platform App Package Inspector");
    if let Some(rv) = &info.rules_version {
        html.push_str(" · ");
        html.push_str(&escape_html(rv));
    }
    html.push_str("</footer></main>");

    // 14. 离线库详情弹窗（仅在存在命中的规则详情时注入 JSON 与交互脚本）
    if !info.rule_details.is_empty() {
        let json_raw = serde_json::to_string(&info.rule_details).unwrap_or_else(|_| "{}".to_string());
        // 防止数据中出现 "</script>" 或 "<!--" 破坏内联脚本块
        let json_safe = json_raw.replace("</", "<\\/").replace("<!--", "<\\!--");
        html.push_str(RULE_MODAL_HTML);
        html.push_str("<script id=\"applook-rule-data\" type=\"application/json\">");
        html.push_str(&json_safe);
        html.push_str("</script><script>");
        html.push_str(RULE_MODAL_JS);
        html.push_str("</script>");
    }

    html.push_str("</body></html>");
    html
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
body {
  margin: 0; padding: 18px;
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
  font-size: 12px; font-weight: 600; transition: all 0.14s ease;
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
"#;

const RULE_MODAL_HTML: &str = r##"
<div id="ld-backdrop" class="ld-backdrop" role="dialog" aria-modal="true" aria-labelledby="ld-title">
  <div class="ld-modal" id="ld-modal">
    <div class="ld-header">
      <div class="ld-title-wrap">
        <div class="ld-title-row">
          <span id="ld-cat" class="rule-cat cat-sdk">SDK</span>
          <h3 id="ld-title" class="ld-title"></h3>
        </div>
        <div id="ld-meta" class="ld-meta"></div>
      </div>
      <button type="button" id="ld-close" class="ld-close" aria-label="关闭">✕</button>
    </div>
    <div>
      <div class="ld-lang-row">
        <span class="ld-section-lbl">简介说明</span>
        <div id="ld-lang-tabs" class="ld-lang-tabs" style="display:none;">
          <button type="button" class="ld-lang-btn active" data-lang="zh">中文</button>
          <button type="button" class="ld-lang-btn" data-lang="en">EN</button>
        </div>
      </div>
      <p id="ld-desc" class="ld-desc"></p>
    </div>
    <div id="ld-sources-wrap" style="display:none;">
      <div class="ld-section-lbl" style="margin-bottom:6px;">本包命中项</div>
      <div id="ld-sources" class="ld-sources"></div>
    </div>
    <div id="ld-contrib" class="ld-contrib" style="display:none;"></div>
    <div id="ld-footer" class="ld-footer" style="display:none;">
      <div class="ld-link-group">
        <a id="ld-link" class="ld-link" href="#" target="_blank" rel="noopener noreferrer"></a>
        <button type="button" id="ld-copy" class="ld-copy-btn">复制链接</button>
      </div>
    </div>
  </div>
</div>
"##;

const RULE_MODAL_JS: &str = r#"
(function() {
  var dataEl = document.getElementById('applook-rule-data');
  if (!dataEl) return;
  var rules = {};
  try { rules = JSON.parse(dataEl.textContent || '{}'); } catch (e) { return; }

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
  var currentLang = 'zh';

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
    descEl.textContent = text || '该规则来自离线 LibChecker-Rules 规则库，上游暂未收录详细文字说明。';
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
    if (r.dev_team) metas.push('开发团队：' + r.dev_team);
    if (r.rule_source) metas.push('规则库：' + r.rule_source);
    metaEl.textContent = metas.join('  ·  ');

    var hasZh = !!(r.description_zh && r.description_zh.trim());
    var hasEn = !!(r.description_en && r.description_en.trim());
    currentLang = hasZh ? 'zh' : 'en';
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
      contribEl.textContent = '规则贡献者：' + r.contributors.join(', ');
    } else {
      contribEl.style.display = 'none';
    }

    if (r.source_link && /^https?:\/\//i.test(r.source_link)) {
      footerEl.style.display = 'flex';
      linkEl.href = r.source_link;
      linkEl.textContent = '🔗 ' + r.source_link;
      copyBtn.textContent = '复制链接';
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
      currentLang = langBtn.getAttribute('data-lang') || 'zh';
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
        copyBtn.textContent = '已复制 ✓';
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
      copyBtn.textContent = '已复制 ✓';
    } catch (e) {}
    document.body.removeChild(ta);
  }
})();
"#;
