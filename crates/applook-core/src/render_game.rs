//! 主机游戏包专属高颜值 HTML 预览渲染器（深度参考 Loopayeh/pkg-viewer 布局）
//! - 宽屏双栏（左氛围封面卡 + 右侧多 Tab 工作台），窄屏自适应上下折叠
//! - 内置 5 个离线交互标签页：Info（概览）/ Files（文件清单）/ Images（内嵌图集）/ Trophies（奖杯列表）/ Details（全量原始参数）
//! - 内置纯离线 Canvas 分享规格卡 PNG 导出（1200x630 玻璃拟态）与摘要/规范文件名一键复制

use crate::i18n::Lang;
use crate::model::{GamePackageInfo, PackageInfo};

/// 当 `info.game` 存在时，渲染主机游戏包专属完整 HTML 页面（完整支持 14 国语言）
pub fn render_game_html(
    info: &PackageInfo,
    game: &GamePackageInfo,
    custom_css: Option<&str>,
    lang: Lang,
) -> String {
    let t = lang.strings();
    let g = lang.game_strings();
    let mut html = String::with_capacity(48 * 1024);

    let title = info
        .app_name
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(&info.file_name);

    let (platform_cls, accent_hex) = match game.console.as_str() {
        "PS5" => ("gp-ps5", "#2563eb"),
        "PS4" => ("gp-ps4", "#1d4ed8"),
        "PS3" => ("gp-ps3", "#4f46e5"),
        "PS2" => ("gp-ps2", "#1e40af"),
        "Switch" => ("gp-switch", "#e11d48"),
        "Wii U" => ("gp-wiiu", "#009ac7"),
        "Xbox 360" => ("gp-xbox", "#16a34a"),
        _ => ("gp-default", "#64748b"),
    };

    html.push_str("<!DOCTYPE html><html lang=\"");
    html.push_str(t.html_lang);
    html.push_str("\" dir=\"");
    html.push_str(t.dir);
    html.push_str("\"><head><meta charset=\"UTF-8\">");
    html.push_str("<meta name=\"color-scheme\" content=\"light dark\">");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">");
    html.push_str("<style>");
    html.push_str(GAME_CSS);
    if let Some(extra) = custom_css {
        html.push('\n');
        html.push_str(extra);
    }
    html.push_str("</style></head><body>");

    // 主容器
    html.push_str("<div class=\"gp-shell\">");

    // ==================== 左侧：氛围封面卡 ====================
    html.push_str("<aside class=\"gp-cover-pane ");
    html.push_str(platform_cls);
    html.push_str("\">");
    if let Some(bg) = &game.background_png_base64 {
        html.push_str("<div class=\"gp-ambient-bg\" style=\"background-image:url('data:image/png;base64,");
        html.push_str(bg);
        html.push_str("')\"></div>");
    } else if let Some(ic) = &info.icon_png_base64 {
        html.push_str("<div class=\"gp-ambient-bg\" style=\"background-image:url('data:image/png;base64,");
        html.push_str(ic);
        html.push_str("')\"></div>");
    } else {
        html.push_str("<div class=\"gp-ambient-fallback\"></div>");
    }
    html.push_str("<div class=\"gp-ambient-scrim\"></div>");

    html.push_str("<div class=\"gp-cover-inner\">");
    html.push_str("<div class=\"gp-art-frame\">");
    if let Some(b64) = &info.icon_png_base64 {
        html.push_str("<img id=\"gp-cover-img\" class=\"gp-cover-img\" alt=\"Game Cover\" src=\"data:image/png;base64,");
        html.push_str(b64);
        html.push_str("\"/>");
    } else {
        html.push_str("<div class=\"gp-cover-fallback\" style=\"background:");
        html.push_str(accent_hex);
        html.push_str(";\"><span>");
        html.push_str(&escape_html(&info.badge));
        html.push_str("</span></div>");
    }
    html.push_str("</div>");

    // 封面下方：格式小方标 + 标题 + 文件名
    html.push_str("<div class=\"gp-title-block\">");
    html.push_str("<span class=\"gp-fmt-tag ");
    html.push_str(platform_cls);
    html.push_str("\">");
    html.push_str(&escape_html(&info.badge));
    html.push_str("</span>");
    html.push_str("<h1 class=\"gp-title\">");
    html.push_str(&escape_html(title));
    html.push_str("</h1>");
    html.push_str("</div>");

    html.push_str("<div class=\"gp-filename\" title=\"");
    html.push_str(&escape_html(&info.file_name));
    html.push_str("\">");
    html.push_str(&escape_html(&info.file_name));
    html.push_str("</div>");

    // 左侧底部的快速摘要徽章
    html.push_str("<div class=\"gp-left-pills\">");
    if let Some(ver) = game.content_version.as_deref().or(info.version_name.as_deref()) {
        let v_disp = if ver.starts_with('v') || ver.starts_with('V') {
            ver.to_string()
        } else {
            format!("v{ver}")
        };
        push_span(&mut html, "gp-mini-pill", &v_disp);
    }
    push_span(&mut html, "gp-mini-pill", &info.file_size_human);
    if let Some(fw) = &game.required_firmware {
        push_span(&mut html, "gp-mini-pill", &format!("FW {fw}"));
    }
    html.push_str("</div>");

    html.push_str("</div></aside>");

    // ==================== 右侧：多 Tab 工作台 ====================
    html.push_str("<section class=\"gp-main-pane\">");

    let has_files = !game.files.is_empty();
    let has_images = !game.media_images.is_empty();
    let has_trophies = game.trophies.as_ref().is_some_and(|tr| tr.total > 0);
    let has_details = !game.raw_params.is_empty();

    // Tab 导航栏
    html.push_str("<nav class=\"gp-tabbar\" role=\"tablist\">");
    push_tab_btn(&mut html, "info", g.tab_info, None, true);
    if has_files {
        push_tab_btn(&mut html, "files", g.tab_files, Some(game.files.len()), false);
    }
    if has_images {
        push_tab_btn(&mut html, "images", g.tab_images, Some(game.media_images.len()), false);
    }
    if has_trophies {
        let cnt = game.trophies.as_ref().map(|x| x.total).unwrap_or(0);
        push_tab_btn(&mut html, "trophies", g.tab_trophies, Some(cnt), false);
    }
    if has_details {
        push_tab_btn(&mut html, "details", g.tab_details, Some(game.raw_params.len()), false);
    }
    html.push_str("</nav>");

    // ---------- Tab 1: Info ----------
    html.push_str("<div class=\"gp-tabpanel active\" data-panel=\"info\">");

    // 警告条
    if !info.warnings.is_empty() {
        html.push_str("<div class=\"gp-alert\">");
        for w in &info.warnings {
            html.push_str("<div>⚠ ");
            html.push_str(&escape_html(w));
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }

    // Content ID / Primary ID 独立高亮栏（参考 pkg-viewer 顶部条）
    let primary_id_label = if game.content_id.is_some() {
        "CONTENT ID"
    } else if game.title_id.is_some() {
        "TITLE ID"
    } else {
        "PACKAGE ID"
    };
    if let Some(pid) = game
        .content_id
        .as_deref()
        .or(game.title_id.as_deref())
        .or(info.package_id.as_deref())
    {
        html.push_str("<div class=\"gp-id-bar\">");
        html.push_str("<span class=\"gp-id-lbl\">");
        html.push_str(primary_id_label);
        html.push_str("</span>");
        html.push_str("<code class=\"gp-id-val\">");
        html.push_str(&escape_html(pid));
        html.push_str("</code>");
        html.push_str("<button type=\"button\" class=\"gp-btn gp-btn-sm\" data-copy=\"");
        html.push_str(&escape_html(pid));
        html.push_str("\">");
        html.push_str(g.btn_copy);
        html.push_str("</button></div>");
    }

    // 2 列核心规格网格（参考 pkg-viewer）
    html.push_str("<div class=\"gp-spec-grid\">");
    if let Some(tid) = &game.title_id {
        push_spec(&mut html, "TITLE ID", tid);
    }
    if let Some(cid) = &game.concept_id {
        push_spec(&mut html, "CONCEPT ID", cid);
    }
    if let Some(mid) = &game.media_id {
        push_spec(&mut html, "MEDIA ID", mid);
    }
    if let Some(cv) = &game.content_version {
        push_spec(&mut html, "CONTENT VER", cv);
    }
    if let Some(mv) = &game.master_version {
        push_spec(&mut html, "MASTER / BASE VER", mv);
    }
    if let Some(fw) = &game.required_firmware {
        push_spec(&mut html, "MIN. SYSTEM", fw);
    }
    if let Some(drm) = &game.drm_type {
        push_spec(&mut html, "DRM", drm);
    }
    if let Some(dist) = &game.distribution {
        let sig_val = match game.is_official {
            Some(true) => "official".to_string(),
            Some(false) => "debug / fake".to_string(),
            None => dist.clone(),
        };
        push_spec(&mut html, "SIGNATURE", &sig_val);
    }
    if let Some(sdk) = &game.sdk_version {
        push_spec(&mut html, "SDK", sdk);
    }
    if let Some(pfs) = &game.pfs_image_summary {
        push_spec(&mut html, "PFS IMAGE", pfs);
    }
    if let Some(ec) = game.entry_count {
        push_spec(&mut html, "ENTRIES", &ec.to_string());
    }
    if let Some(lc) = game.language_count {
        push_spec(&mut html, "LANGUAGES", &lc.to_string());
    }
    if let Some(bd) = &game.build_date {
        push_spec(&mut html, "BUILT", bd);
    }
    if let Some(pub_name) = &info.publisher {
        push_spec(&mut html, "PUBLISHER", pub_name);
    }
    for ef in &info.extra_fields {
        push_spec(&mut html, &ef.key.to_ascii_uppercase(), &ef.value);
    }
    html.push_str("</div>");

    // 彩色状态胶囊行（平台 / 区服 / 体积 / 类型 / OFC-FPKG）
    html.push_str("<div class=\"gp-badge-row\">");
    if let Some(container) = &game.container {
        push_span(&mut html, "gp-chip gp-chip-platform", container);
    }
    if let Some(reg) = &game.region {
        push_span(&mut html, "gp-chip gp-chip-region", reg);
    }
    push_span(&mut html, "gp-chip gp-chip-size", &info.file_size_human);
    if let Some(cat) = &game.category {
        push_span(&mut html, "gp-chip gp-chip-type", cat);
    }
    if let Some(dist) = &game.distribution {
        let cls = match game.is_official {
            Some(true) => "gp-chip gp-chip-ofc",
            Some(false) => "gp-chip gp-chip-fpkg",
            None => "gp-chip gp-chip-size",
        };
        let short_dist = if dist.contains("OFC") {
            "OFC"
        } else if dist.contains("FPKG") {
            "FPKG"
        } else if dist.contains("LIH") {
            "LIH"
        } else {
            dist.as_str()
        };
        push_span(&mut html, cls, short_dist);
    }
    if let Some(tr) = &game.trophies {
        push_span(
            &mut html,
            "gp-chip gp-chip-trophy",
            &format!("🏆 {} Trophies", tr.total),
        );
    }
    html.push_str("</div>");

    // 包体积构成条
    if !info.size_breakdown.is_empty() {
        html.push_str("<div class=\"gp-breakdown\">");
        html.push_str("<div class=\"gp-sec-head\"><span>");
        html.push_str(g.lbl_breakdown);
        html.push_str("</span><span>");
        html.push_str(&escape_html(&info.file_size_human));
        html.push_str("</span></div><div class=\"gp-size-bar\">");
        for seg in &info.size_breakdown {
            if seg.percent < 0.2 {
                continue;
            }
            html.push_str(&format!(
                "<span style=\"width:{:.2}%;background:{};\" title=\"{}: {} ({:.1}%)\"></span>",
                seg.percent,
                seg_color(&seg.key),
                escape_html(&seg.label),
                escape_html(&seg.bytes_human),
                seg.percent
            ));
        }
        html.push_str("</div><div class=\"gp-size-legend\">");
        for seg in &info.size_breakdown {
            html.push_str(&format!(
                "<span><i style=\"background:{};\"></i><b>{}</b> {} ({:.1}%)</span>",
                seg_color(&seg.key),
                escape_html(&seg.label),
                escape_html(&seg.bytes_human),
                seg.percent
            ));
        }
        html.push_str("</div></div>");
    }

    // 规范重命名预览与快捷动作栏（复制摘要 / 导出分享卡片 PNG / 复制规范名）
    let plain_summary = build_plain_spec_summary(info, game);
    html.push_str("<div class=\"gp-actions\">");
    html.push_str("<button type=\"button\" class=\"gp-btn\" data-copy=\"");
    html.push_str(&escape_html(&plain_summary));
    html.push_str("\">📋 ");
    html.push_str(g.btn_copy_info);
    html.push_str("</button>");

    html.push_str("<button type=\"button\" class=\"gp-btn gp-btn-primary\" id=\"gp-export-card\">🖼 ");
    html.push_str(g.btn_export_card);
    html.push_str("</button>");

    if let Some(suggested) = &game.suggested_filename {
        html.push_str("<button type=\"button\" class=\"gp-btn\" data-copy=\"");
        html.push_str(&escape_html(suggested));
        html.push_str("\" title=\"");
        html.push_str(&escape_html(suggested));
        html.push_str("\">🏷 ");
        html.push_str(g.btn_copy_clean_name);
        html.push_str("</button>");
    }
    html.push_str("</div>");

    if let Some(suggested) = &game.suggested_filename {
        html.push_str("<div class=\"gp-rename-hint\"><span>");
        html.push_str(g.lbl_suggested_rename);
        html.push_str("</span><code>");
        html.push_str(&escape_html(suggested));
        html.push_str("</code></div>");
    }

    html.push_str("</div>"); // end Info panel

    // ---------- Tab 2: Files ----------
    if has_files {
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"files\">");
        html.push_str("<div class=\"gp-filter-bar\">");
        html.push_str("<input type=\"search\" class=\"gp-search\" data-scope=\"files\" placeholder=\"");
        html.push_str(g.ph_filter_files);
        html.push_str("\"/>");
        html.push_str("<span class=\"gp-filter-cnt\" data-cnt=\"files\"></span></div>");
        html.push_str("<div class=\"gp-table-wrap\"><table class=\"gp-table\" data-list=\"files\"><thead><tr><th>");
        html.push_str(g.col_path);
        html.push_str("</th><th>");
        html.push_str(g.col_type);
        html.push_str("</th><th class=\"num\">");
        html.push_str(g.col_size);
        html.push_str("</th></tr></thead><tbody>");
        for f in game.files.iter().take(500) {
            html.push_str("<tr><td><code>");
            html.push_str(&escape_html(&f.path));
            html.push_str("</code></td><td>");
            if let Some(c) = &f.codec {
                html.push_str("<span class=\"gp-codec\">");
                html.push_str(&escape_html(c));
                html.push_str("</span>");
            } else {
                html.push_str("<span class=\"gp-muted\">-</span>");
            }
            html.push_str("</td><td class=\"num\">");
            html.push_str(&escape_html(&f.size_human));
            html.push_str("</td></tr>");
        }
        html.push_str("</tbody></table></div></div>");
    }

    // ---------- Tab 3: Images ----------
    if has_images {
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"images\">");
        html.push_str("<div class=\"gp-img-grid\">");
        for img in &game.media_images {
            html.push_str("<figure class=\"gp-img-card\">");
            html.push_str("<img src=\"data:image/png;base64,");
            html.push_str(&img.png_base64);
            html.push_str("\" alt=\"");
            html.push_str(&escape_html(&img.name));
            html.push_str("\" class=\"gp-gallery-img\"/>");
            html.push_str("<figcaption><code>");
            html.push_str(&escape_html(&img.name));
            html.push_str("</code><span>");
            html.push_str(&format!("{} × {}", img.width, img.height));
            html.push_str("</span></figcaption></figure>");
        }
        html.push_str("</div></div>");
    }

    // ---------- Tab 4: Trophies ----------
    if let Some(tr) = game.trophies.as_ref().filter(|x| x.total > 0) {
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"trophies\">");
        html.push_str("<div class=\"gp-trophy-bar\">");
        html.push_str("<div class=\"gp-trophy-meta\">");
        html.push_str(&format!(
            "<b>{} {}</b>",
            tr.total,
            g.unit_trophies
        ));
        if let Some(fmt) = &tr.format {
            html.push_str(&format!(" <span class=\"gp-codec\">{}</span>", escape_html(fmt)));
        }
        if let Some(np) = &tr.np_comm_id {
            html.push_str(&format!(" <code>{}</code>", escape_html(np)));
        }
        html.push_str("</div><div class=\"gp-trophy-grades\">");
        if tr.platinum > 0 {
            html.push_str(&format!("<span class=\"tg-plat\">🏆 {}</span>", tr.platinum));
        }
        if tr.gold > 0 {
            html.push_str(&format!("<span class=\"tg-gold\">🥇 {}</span>", tr.gold));
        }
        if tr.silver > 0 {
            html.push_str(&format!("<span class=\"tg-silver\">🥈 {}</span>", tr.silver));
        }
        if tr.bronze > 0 {
            html.push_str(&format!("<span class=\"tg-bronze\">🥉 {}</span>", tr.bronze));
        }
        html.push_str("</div></div>");

        html.push_str("<div class=\"gp-filter-bar\">");
        html.push_str("<input type=\"search\" class=\"gp-search\" data-scope=\"trophies\" placeholder=\"");
        html.push_str(g.ph_filter_trophies);
        html.push_str("\"/>");
        html.push_str("<span class=\"gp-filter-cnt\" data-cnt=\"trophies\"></span></div>");

        html.push_str("<div class=\"gp-table-wrap\"><table class=\"gp-table gp-trophy-table\" data-list=\"trophies\"><thead><tr><th style=\"width:48px\"></th><th style=\"width:52px\">ID</th><th style=\"width:84px\">");
        html.push_str(g.col_grade);
        html.push_str("</th><th>");
        html.push_str(g.col_name_detail);
        html.push_str("</th></tr></thead><tbody>");
        for item in &tr.items {
            let grade_cls = match item.grade.as_str() {
                "Platinum" => "tg-plat",
                "Gold" => "tg-gold",
                "Silver" => "tg-silver",
                _ => "tg-bronze",
            };
            html.push_str("<tr><td>");
            if let Some(ib) = &item.icon_base64 {
                html.push_str("<img class=\"gp-tr-icon\" src=\"data:image/png;base64,");
                html.push_str(ib);
                html.push_str("\" alt=\"\"/>");
            } else {
                html.push_str("<div class=\"gp-tr-placeholder\">🏆</div>");
            }
            html.push_str("</td><td><code>");
            html.push_str(&escape_html(&item.id));
            html.push_str("</code></td><td><span class=\"gp-grade ");
            html.push_str(grade_cls);
            html.push_str("\">");
            html.push_str(&escape_html(&item.grade));
            html.push_str("</span></td><td><div class=\"gp-tr-name\">");
            html.push_str(&escape_html(&item.name));
            if item.hidden {
                html.push_str(" <span class=\"gp-hidden-tag\">");
                html.push_str(g.tag_hidden);
                html.push_str("</span>");
            }
            html.push_str("</div>");
            if let Some(det) = &item.detail {
                html.push_str("<div class=\"gp-tr-det\">");
                html.push_str(&escape_html(det));
                html.push_str("</div>");
            }
            html.push_str("</td></tr>");
        }
        html.push_str("</tbody></table></div></div>");
    }

    // ---------- Tab 5: Details ----------
    if has_details {
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"details\">");
        html.push_str("<div class=\"gp-filter-bar\">");
        html.push_str("<input type=\"search\" class=\"gp-search\" data-scope=\"details\" placeholder=\"");
        html.push_str(g.ph_filter_details);
        html.push_str("\"/>");
        html.push_str("<span class=\"gp-filter-cnt\" data-cnt=\"details\"></span></div>");
        html.push_str("<div class=\"gp-table-wrap\"><table class=\"gp-table\" data-list=\"details\"><thead><tr><th style=\"width:220px\">Key</th><th>Value</th></tr></thead><tbody>");
        for kv in &game.raw_params {
            html.push_str("<tr><td><code>");
            html.push_str(&escape_html(&kv.key));
            html.push_str("</code></td><td class=\"gp-kv-cell\"><code>");
            html.push_str(&escape_html(&kv.value));
            html.push_str("</code><button type=\"button\" class=\"gp-copy-tiny\" data-copy=\"");
            html.push_str(&escape_html(&kv.value));
            html.push_str("\">📋</button></td></tr>");
        }
        html.push_str("</tbody></table></div></div>");
    }

    // 底部状态条（参考 pkg-viewer 底部状态行）
    html.push_str("<footer class=\"gp-statusbar\">");
    html.push_str("<span class=\"gp-dot\" style=\"background:");
    html.push_str(accent_hex);
    html.push_str(";\"></span><span>");
    html.push_str(&escape_html(&build_status_bar_text(info, game)));
    html.push_str("</span><a class=\"gp-brand\" href=\"https://github.com/lx8s8/applook\" target=\"_blank\" rel=\"noopener\">AppLook</a></footer>");

    html.push_str("</section></div>"); // end gp-main-pane & gp-shell

    // 分享卡片预览 Lightbox 弹窗 + 离线数据 JSON
    let card_payload = serde_json::json!({
        "title": title,
        "badge": info.badge,
        "console": game.console,
        "container": game.container,
        "contentId": game.content_id,
        "titleId": game.title_id,
        "version": game.content_version.as_deref().or(info.version_name.as_deref()),
        "firmware": game.required_firmware,
        "region": game.region,
        "category": game.category,
        "distribution": game.distribution,
        "size": info.file_size_human,
        "entries": game.entry_count,
        "accent": accent_hex,
    });
    let safe_json = card_payload.to_string().replace("</", "<\\/");
    html.push_str("<script id=\"gp-card-meta\" type=\"application/json\">");
    html.push_str(&safe_json);
    html.push_str("</script>");

    html.push_str("<div id=\"gp-lightbox\" class=\"gp-lightbox\"><div class=\"gp-lb-inner\"><img id=\"gp-lb-img\" alt=\"Preview\"/><div class=\"gp-lb-bar\"><button type=\"button\" id=\"gp-lb-copy\" class=\"gp-btn\">");
    html.push_str(g.btn_copy_image);
    html.push_str("</button><a id=\"gp-lb-dl\" class=\"gp-btn gp-btn-primary\" download=\"applook-card.png\">");
    html.push_str(g.btn_save_png);
    html.push_str("</a><button type=\"button\" id=\"gp-lb-close\" class=\"gp-btn\">");
    html.push_str(g.btn_close);
    html.push_str("</button></div></div></div>");

    html.push_str("<script>");
    html.push_str(GAME_UI_JS);
    html.push_str("</script></body></html>");
    html
}

/// 向 HTML 写入单个 Tab 导航按钮（支持可选条目计数徽章）
fn push_tab_btn(html: &mut String, id: &str, label: &str, count: Option<usize>, active: bool) {
    html.push_str("<button type=\"button\" role=\"tab\" class=\"gp-tab");
    if active {
        html.push_str(" active");
    }
    html.push_str("\" data-tab=\"");
    html.push_str(id);
    html.push_str("\">");
    html.push_str(&escape_html(label));
    if let Some(c) = count {
        html.push_str("<span class=\"gp-tab-cnt\">");
        html.push_str(&c.to_string());
        html.push_str("</span>");
    }
    html.push_str("</button>");
}

/// 向规格网格写入单个键值规格项（空值或占位横杠自动忽略）
fn push_spec(html: &mut String, label: &str, val: &str) {
    if val.trim().is_empty() || val.trim() == "-" {
        return;
    }
    html.push_str("<div class=\"gp-spec\"><div class=\"gp-spec-k\">");
    html.push_str(&escape_html(label));
    html.push_str("</div><div class=\"gp-spec-v\">");
    html.push_str(&escape_html(val));
    html.push_str("</div></div>");
}

/// 向 HTML 写入带指定样式类的 span 徽章元素
fn push_span(html: &mut String, cls: &str, txt: &str) {
    html.push_str("<span class=\"");
    html.push_str(cls);
    html.push_str("\">");
    html.push_str(&escape_html(txt));
    html.push_str("</span>");
}

/// 汇总底部状态栏摘要文案（类型、区服、版本、固件与条目数）
fn build_status_bar_text(info: &PackageInfo, game: &GamePackageInfo) -> String {
    let mut parts = Vec::new();
    if let Some(cat) = &game.category {
        parts.push(cat.clone());
    }
    if let Some(reg) = game.region_short.as_deref().or(game.region.as_deref()) {
        parts.push(format!("({reg})"));
    }
    if let Some(v) = game.content_version.as_deref().or(info.version_name.as_deref()) {
        let vv = if v.starts_with('v') || v.starts_with('V') {
            v.to_string()
        } else {
            format!("v{v}")
        };
        parts.push(vv);
    }
    if let Some(fw) = &game.required_firmware {
        parts.push(format!("System {fw}"));
    }
    if let Some(ec) = game.entry_count {
        parts.push(format!("{ec} entries"));
    }
    if parts.is_empty() {
        info.kind_label.clone()
    } else {
        parts.join(" · ")
    }
}

/// 生成用于剪贴板一键复制的纯文本游戏规格摘要
fn build_plain_spec_summary(info: &PackageInfo, game: &GamePackageInfo) -> String {
    let mut lines = Vec::new();
    let title = info.app_name.as_deref().unwrap_or(&info.file_name);
    lines.push(format!("{title} [{}]", game.console));
    if let Some(cid) = &game.content_id {
        lines.push(format!("Content ID: {cid}"));
    }
    if let Some(tid) = &game.title_id {
        lines.push(format!("Title ID: {tid}"));
    }
    if let Some(v) = game.content_version.as_deref().or(info.version_name.as_deref()) {
        lines.push(format!("Version: {v}"));
    }
    if let Some(fw) = &game.required_firmware {
        lines.push(format!("Min. System: {fw}"));
    }
    if let Some(reg) = &game.region {
        lines.push(format!("Region: {reg}"));
    }
    if let Some(dist) = &game.distribution {
        lines.push(format!("Package: {dist}"));
    }
    lines.push(format!("Size: {}", info.file_size_human));
    lines.join("\n")
}

/// 按体积构成段键名返回对应的主题色十六进制值
fn seg_color(key: &str) -> &'static str {
    match key {
        "binary" => "#3b82f6",
        "resources" => "#10b981",
        "assets" => "#f59e0b",
        "native" => "#8b5cf6",
        _ => "#64748b",
    }
}

/// 对文本执行基础 HTML 实体转义防止标签注入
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

const GAME_CSS: &str = r#"
:root {
  --bg: #f1f4f9;
  --surface: #ffffff;
  --surface-2: #f5f7fb;
  --border: #dfe4ec;
  --text: #141821;
  --muted: #606b7d;
  --code-bg: #eef2f7;
  --accent: #2563eb;
  --alert-bg: #fff3e0;
  --alert-border: #f59e0b;
  --alert-text: #92400e;
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #111318;
    --surface: #181b22;
    --surface-2: #1f232c;
    --border: #2c3240;
    --text: #eef1f7;
    --muted: #93a0b4;
    --code-bg: #13161c;
    --accent: #3b82f6;
    --alert-bg: #352514;
    --alert-border: #b45309;
    --alert-text: #fde68a;
  }
}
* { box-sizing: border-box; }
html {
  height: 100%;
  color-scheme: light dark;
  background: var(--surface);
}
body {
  height: 100%;
  margin: 0; padding: 0;
  overflow: hidden;
  background: var(--surface); color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  font-size: 13px; line-height: 1.48;
}
.gp-shell {
  width: 100%; height: 100vh; max-width: none; margin: 0;
  display: grid; grid-template-columns: 256px minmax(0, 1fr);
  background: var(--surface);
  overflow: hidden;
}
@media (max-width: 680px) {
  html, body { height: auto; overflow-y: auto; }
  .gp-shell { height: auto; min-height: 100vh; grid-template-columns: 1fr; overflow: visible; }
}

/* 左侧氛围封面栏：独立 GPU 合成层锁定，切 Tab 或滚动右侧时零重绘零闪烁 */
.gp-cover-pane {
  position: relative; overflow: hidden; height: 100%;
  display: flex; flex-direction: column; justify-content: center;
  padding: 20px 18px; border-right: 1px solid var(--border);
  color: #f8fafc; background: #141824;
  contain: layout paint style;
  transform: translateZ(0);
}
@media (max-width: 680px) {
  .gp-cover-pane { height: auto; border-right: none; border-bottom: 1px solid var(--border); }
}
.gp-ambient-bg {
  position: absolute; inset: -24px;
  background-size: cover; background-position: center;
  filter: blur(22px) saturate(1.32) brightness(0.55);
  transform: scale(1.12) translateZ(0);
  will-change: transform;
  backface-visibility: hidden;
  pointer-events: none;
}
.gp-ambient-fallback {
  position: absolute; inset: 0;
  background: radial-gradient(circle at 30% 20%, rgba(59,130,246,0.45), rgba(17,24,39,0.95));
}
.gp-ps5 .gp-ambient-fallback { background: radial-gradient(circle at 30% 20%, #2563eb, #0f172a 75%); }
.gp-ps4 .gp-ambient-fallback { background: radial-gradient(circle at 30% 20%, #1d4ed8, #0f172a 75%); }
.gp-ps2 .gp-ambient-fallback { background: radial-gradient(circle at 30% 20%, #1e40af, #0f172a 75%); }
.gp-switch .gp-ambient-fallback { background: radial-gradient(circle at 30% 20%, #e11d48, #18181b 75%); }
.gp-wiiu .gp-ambient-fallback { background: radial-gradient(circle at 30% 20%, #009ac7, #0f172a 75%); }
.gp-xbox .gp-ambient-fallback { background: radial-gradient(circle at 30% 20%, #16a34a, #0f172a 75%); }
.gp-ambient-scrim {
  position: absolute; inset: 0;
  background: linear-gradient(180deg, rgba(12,15,22,0.28) 0%, rgba(12,15,22,0.86) 100%);
}
.gp-cover-inner {
  position: relative; z-index: 2;
  display: flex; flex-direction: column; align-items: center; gap: 14px;
}
.gp-art-frame {
  width: 214px; height: 214px; border-radius: 18px; overflow: hidden;
  box-shadow: 0 14px 32px rgba(0,0,0,0.52), 0 0 0 1px rgba(255,255,255,0.16);
  background: rgba(255,255,255,0.06);
}
.gp-cover-img { width: 100%; height: 100%; object-fit: cover; display: block; }
.gp-cover-fallback {
  width: 100%; height: 100%; display: flex; align-items: center; justify-content: center;
  font-size: 32px; font-weight: 800; letter-spacing: 1px; color: #fff;
}
.gp-title-block {
  width: 100%; display: flex; align-items: flex-start; gap: 8px;
}
.gp-fmt-tag {
  flex: 0 0 auto; margin-top: 2px;
  padding: 2px 7px; border-radius: 6px;
  font-size: 11px; font-weight: 800; color: #fff; letter-spacing: 0.4px;
  background: #3b82f6;
}
.gp-fmt-tag.gp-switch { background: #e11d48; }
.gp-fmt-tag.gp-wiiu { background: #009ac7; }
.gp-fmt-tag.gp-xbox { background: #16a34a; }
.gp-fmt-tag.gp-ps3 { background: #6366f1; }
.gp-fmt-tag.gp-ps2 { background: #1e40af; }
.gp-title {
  margin: 0; font-size: 16.5px; font-weight: 800; line-height: 1.3;
  color: #ffffff; word-break: break-word;
  text-shadow: 0 1px 6px rgba(0,0,0,0.45);
}
.gp-filename {
  width: 100%; font-size: 11px; color: rgba(226,232,240,0.72);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
.gp-left-pills {
  width: 100%; display: flex; flex-wrap: wrap; gap: 6px;
}
.gp-mini-pill {
  padding: 2px 8px; border-radius: 6px; font-size: 11px; font-weight: 600;
  background: rgba(255,255,255,0.12); border: 1px solid rgba(255,255,255,0.18);
  color: #f1f5f9; backdrop-filter: blur(6px);
}

/* 右侧多 Tab 工作台：顶底固定、仅内容区内部滚动，彻底消除下方留白与 Tab 切换跳动 */
.gp-main-pane {
  display: flex; flex-direction: column; min-width: 0; height: 100%; min-height: 0;
  overflow: hidden; background: var(--surface);
}
.gp-tabbar {
  flex: 0 0 auto;
  display: flex; align-items: center; gap: 4px;
  padding: 8px 14px; border-bottom: 1px solid var(--border);
  background: var(--surface-2); flex-wrap: nowrap; overflow-x: auto;
}
.gp-tab {
  appearance: none; border: 1px solid transparent;
  background: transparent; color: var(--muted);
  padding: 5px 10px; border-radius: 7px; white-space: nowrap; flex: 0 0 auto;
  font-size: 12.5px; font-weight: 600; cursor: pointer; font-family: inherit;
  display: inline-flex; align-items: center; gap: 5px;
}
.gp-tab:hover { color: var(--text); background: rgba(128,128,128,0.08); }
.gp-tab.active {
  background: var(--surface); color: var(--text);
  border-color: var(--border);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
}
.gp-tab-cnt {
  font-size: 10.5px; font-weight: 700; padding: 0 6px; border-radius: 999px;
  background: var(--code-bg); color: var(--muted);
}

.gp-tabpanel {
  display: none; padding: 11px 16px;
  flex: 1 1 auto; min-height: 0; overflow-y: auto;
  scrollbar-gutter: stable;
}
.gp-tabpanel.active { display: flex; flex-direction: column; gap: 9px; }

.gp-alert {
  background: var(--alert-bg); border: 1px solid var(--alert-border);
  color: var(--alert-text); border-radius: 9px; padding: 9px 12px;
  font-size: 12px; font-weight: 600;
}

.gp-id-bar {
  display: flex; align-items: center; gap: 10px;
  padding: 8px 11px; border-radius: 9px;
  background: var(--code-bg); border: 1px solid var(--border);
}
.gp-id-lbl {
  font-size: 10.5px; font-weight: 700; color: var(--muted);
  letter-spacing: 0.5px; flex: 0 0 auto;
}
.gp-id-val {
  flex: 1 1 auto; min-width: 0; font-size: 12.5px; font-weight: 700;
  color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

/* 2 列大字规格网格 */
.gp-spec-grid {
  display: grid; grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 7px 16px;
}
@media (max-width: 520px) {
  .gp-spec-grid { grid-template-columns: 1fr; }
}
.gp-spec { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
.gp-spec-k {
  font-size: 10.5px; font-weight: 700; color: var(--muted);
  letter-spacing: 0.5px; text-transform: uppercase;
}
.gp-spec-v {
  font-size: 13.5px; font-weight: 700; color: var(--text);
  word-break: break-word;
}

/* 彩色状态胶囊（参考 pkg-viewer 底部状态丸） */
.gp-badge-row { display: flex; flex-wrap: wrap; gap: 7px; padding-top: 2px; }
.gp-chip {
  display: inline-flex; align-items: center;
  padding: 3px 10px; border-radius: 999px;
  font-size: 11.5px; font-weight: 700; letter-spacing: 0.1px;
}
.gp-chip-platform { background: #e2e8f0; color: #0f172a; }
@media (prefers-color-scheme: dark) {
  .gp-chip-platform { background: #e5e7eb; color: #111827; }
}
.gp-chip-region { background: #e06c75; color: #fff; }
.gp-chip-size { background: var(--surface-2); color: var(--text); border: 1px solid var(--border); }
.gp-chip-type { background: #22c55e; color: #052e16; }
.gp-chip-ofc { background: #10b981; color: #fff; }
.gp-chip-fpkg { background: #3b82f6; color: #fff; }
.gp-chip-trophy { background: #f59e0b; color: #451a03; }

/* 体积构成条 */
.gp-breakdown {
  padding: 10px 12px; border-radius: 10px;
  background: var(--surface-2); border: 1px solid var(--border);
}
.gp-sec-head {
  display: flex; justify-content: space-between; font-size: 11px; font-weight: 700;
  color: var(--muted); margin-bottom: 6px; letter-spacing: 0.4px;
}
.gp-size-bar {
  display: flex; height: 8px; border-radius: 999px; overflow: hidden;
  background: var(--code-bg); gap: 1px;
}
.gp-size-legend {
  display: flex; flex-wrap: wrap; gap: 6px 12px; margin-top: 7px;
  font-size: 11px; color: var(--muted);
}
.gp-size-legend span { display: inline-flex; align-items: center; gap: 4px; }
.gp-size-legend i { width: 7px; height: 7px; border-radius: 50%; display: inline-block; }
.gp-size-legend b { color: var(--text); }

/* 动作栏与建议命名（自动沉底贴合状态栏，消除面板底部死白） */
.gp-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: auto; padding-top: 6px; }
.gp-btn {
  appearance: none; border: 1px solid var(--border);
  background: var(--surface-2); color: var(--text);
  border-radius: 8px; padding: 6px 12px;
  font-size: 12px; font-weight: 600; cursor: pointer; font-family: inherit;
  text-decoration: none; display: inline-flex; align-items: center; gap: 5px;
  transition: border-color 0.14s ease, background 0.14s ease;
}
.gp-btn:hover { border-color: var(--accent); }
.gp-btn-sm { padding: 3px 9px; font-size: 11.5px; }
.gp-btn-primary { background: var(--accent); border-color: var(--accent); color: #fff; }
.gp-btn-primary:hover { filter: brightness(1.08); }
.gp-btn.copied { border-color: #22c55e; color: #22c55e; }
.gp-rename-hint {
  font-size: 11.5px; color: var(--muted); display: flex; align-items: baseline; gap: 6px; flex-wrap: wrap;
}
.gp-rename-hint code {
  background: var(--code-bg); padding: 2px 7px; border-radius: 5px; color: var(--text);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 11px;
  word-break: break-all;
}

/* 搜索栏与表格 */
.gp-filter-bar { display: flex; align-items: center; gap: 8px; }
.gp-search {
  flex: 1 1 auto; padding: 6px 10px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--code-bg); color: var(--text);
  font-size: 12px; outline: none; font-family: inherit;
}
.gp-search:focus { border-color: var(--accent); }
.gp-filter-cnt { font-size: 11px; color: var(--muted); white-space: nowrap; }
.gp-table-wrap {
  flex: 1 1 auto; min-height: 160px; overflow-y: auto;
  border: 1px solid var(--border); border-radius: 9px;
}
.gp-table { width: 100%; border-collapse: collapse; font-size: 12px; }
.gp-table thead th {
  position: sticky; top: 0; background: var(--surface-2); color: var(--muted);
  text-align: left; padding: 7px 9px; font-size: 11px; font-weight: 700;
  border-bottom: 1px solid var(--border);
}
.gp-table td {
  padding: 6px 9px; border-bottom: 1px solid var(--border); vertical-align: middle;
  word-break: break-word;
}
.gp-table tr:last-child td { border-bottom: none; }
.gp-table .num { text-align: right; white-space: nowrap; font-family: ui-monospace, Menlo, Consolas, monospace; }
.gp-codec {
  display: inline-block; padding: 1px 6px; border-radius: 4px;
  font-size: 10.5px; font-weight: 700; background: var(--code-bg);
  border: 1px solid var(--border); color: var(--text);
}
.gp-muted { color: var(--muted); }
.gp-kv-cell { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
.gp-copy-tiny {
  border: 1px solid var(--border); background: var(--code-bg); color: var(--muted);
  border-radius: 5px; padding: 1px 5px; font-size: 10.5px; cursor: pointer; flex: 0 0 auto;
}

/* 图集画廊 */
.gp-img-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 12px; }
.gp-img-card {
  margin: 0; border: 1px solid var(--border); border-radius: 10px;
  overflow: hidden; background: var(--surface-2); cursor: pointer;
}
.gp-gallery-img { width: 100%; height: 132px; object-fit: contain; background: #0f1218; display: block; }
.gp-img-card figcaption {
  padding: 6px 9px; display: flex; justify-content: space-between; align-items: center;
  font-size: 11px; color: var(--muted);
}

/* 奖杯栏 */
.gp-trophy-bar {
  display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px;
  padding: 9px 12px; border-radius: 9px; background: var(--surface-2); border: 1px solid var(--border);
}
.gp-trophy-meta { display: flex; align-items: center; gap: 8px; font-size: 12.5px; }
.gp-trophy-grades { display: flex; gap: 8px; font-size: 12px; font-weight: 700; }
.tg-plat { color: #60a5fa; }
.tg-gold { color: #f59e0b; }
.tg-silver { color: #94a3b8; }
.tg-bronze { color: #d97706; }
.gp-tr-icon { width: 34px; height: 34px; border-radius: 7px; object-fit: cover; display: block; }
.gp-tr-placeholder {
  width: 34px; height: 34px; border-radius: 7px; background: var(--code-bg);
  display: flex; align-items: center; justify-content: center; font-size: 16px;
}
.gp-grade { font-size: 11px; font-weight: 700; }
.gp-tr-name { font-weight: 700; color: var(--text); }
.gp-tr-det { font-size: 11.5px; color: var(--muted); margin-top: 2px; }
.gp-hidden-tag {
  font-size: 10px; padding: 1px 5px; border-radius: 4px;
  background: rgba(139,92,246,0.16); color: #a78bfa; border: 1px solid rgba(139,92,246,0.35);
}

/* 底部状态栏（永远贴紧视口底边） */
.gp-statusbar {
  flex: 0 0 auto; padding: 8px 16px;
  border-top: 1px solid var(--border); background: var(--surface-2);
  display: flex; align-items: center; gap: 8px; font-size: 11.5px; color: var(--muted);
}
.gp-dot { width: 7px; height: 7px; border-radius: 50%; flex: 0 0 auto; }
.gp-brand { margin-left: auto; opacity: 0.75; font-weight: 600; color: inherit; text-decoration: none; }
.gp-brand:hover { opacity: 1; text-decoration: underline; }

/* Lightbox 弹窗 */
.gp-lightbox {
  position: fixed; inset: 0; z-index: 9999; display: none;
  background: rgba(10,12,18,0.78); backdrop-filter: blur(6px);
  align-items: center; justify-content: center; padding: 20px;
}
.gp-lightbox.open { display: flex; }
.gp-lb-inner {
  max-width: 92vw; max-height: 90vh; display: flex; flex-direction: column; gap: 10px;
  background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 14px;
}
.gp-lb-inner img { max-width: 86vw; max-height: 74vh; object-fit: contain; border-radius: 8px; }
.gp-lb-bar { display: flex; justify-content: flex-end; gap: 8px; }
"#;

const GAME_UI_JS: &str = r#"
(function() {
  // Tab 切换
  var tabs = document.querySelectorAll('.gp-tab');
  var panels = document.querySelectorAll('.gp-tabpanel');
  for (var i = 0; i < tabs.length; i++) {
    tabs[i].addEventListener('click', function() {
      var target = this.getAttribute('data-tab');
      for (var j = 0; j < tabs.length; j++) {
        tabs[j].classList.toggle('active', tabs[j].getAttribute('data-tab') === target);
      }
      for (var k = 0; k < panels.length; k++) {
        panels[k].classList.toggle('active', panels[k].getAttribute('data-panel') === target);
      }
    });
  }

  // 一键复制
  function copyStr(text, btn) {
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
    var btn = ev.target && ev.target.closest ? ev.target.closest('[data-copy]') : null;
    if (btn) {
      ev.preventDefault();
      copyStr(btn.getAttribute('data-copy') || '', btn);
    }
  });

  // 搜索过滤
  var searches = document.querySelectorAll('.gp-search');
  for (var s = 0; s < searches.length; s++) {
    searches[s].addEventListener('input', function() {
      var scope = this.getAttribute('data-scope');
      var q = this.value.trim().toLowerCase();
      var table = document.querySelector('[data-list="' + scope + '"]');
      if (!table) return;
      var rows = table.querySelectorAll('tbody tr');
      var shown = 0;
      for (var r = 0; r < rows.length; r++) {
        var ok = !q || (rows[r].textContent || '').toLowerCase().indexOf(q) !== -1;
        rows[r].style.display = ok ? '' : 'none';
        if (ok) shown++;
      }
      var cnt = document.querySelector('[data-cnt="' + scope + '"]');
      if (cnt) cnt.textContent = q ? (shown + ' / ' + rows.length) : '';
    });
  }

  // Lightbox 大图预览 & 分享卡片 PNG 保存 / 复制（自动桥接 macOS WKWebView 原生保存与剪贴板）
  var lb = document.getElementById('gp-lightbox');
  var lbImg = document.getElementById('gp-lb-img');
  var lbDl = document.getElementById('gp-lb-dl');
  var lbCopy = document.getElementById('gp-lb-copy');
  var lbClose = document.getElementById('gp-lb-close');
  var currentCardDataUrl = '';
  var currentCardName = 'applook-card.png';

  function openLb(dataUrl, fileName) {
    currentCardDataUrl = dataUrl;
    currentCardName = fileName || 'applook-card.png';
    lbImg.src = dataUrl;
    lbDl.href = dataUrl;
    lbDl.setAttribute('download', currentCardName);
    lb.classList.add('open');
  }
  function postToNativeCard(action) {
    if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.applookCard) {
      var b64 = currentCardDataUrl.replace(/^data:image\/[^;]+;base64,/, '');
      window.webkit.messageHandlers.applookCard.postMessage({
        action: action,
        filename: currentCardName,
        base64: b64
      });
      return true;
    }
    return false;
  }
  if (lbDl) {
    lbDl.addEventListener('click', function(ev) {
      if (postToNativeCard('save')) {
        ev.preventDefault();
      }
    });
  }
  if (lbCopy) {
    lbCopy.addEventListener('click', function(ev) {
      ev.preventDefault();
      if (postToNativeCard('copy')) {
        var prev = lbCopy.textContent;
        lbCopy.textContent = '✓';
        lbCopy.classList.add('copied');
        setTimeout(function() { lbCopy.textContent = prev; lbCopy.classList.remove('copied'); }, 1200);
        return;
      }
      if (navigator.clipboard && window.ClipboardItem && currentCardDataUrl) {
        fetch(currentCardDataUrl).then(function(r) { return r.blob(); }).then(function(blob) {
          return navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
        }).then(function() {
          var prev = lbCopy.textContent;
          lbCopy.textContent = '✓';
          lbCopy.classList.add('copied');
          setTimeout(function() { lbCopy.textContent = prev; lbCopy.classList.remove('copied'); }, 1200);
        }).catch(function() {});
      }
    });
  }
  if (lbClose) lbClose.addEventListener('click', function() { lb.classList.remove('open'); });
  if (lb) lb.addEventListener('click', function(e) { if (e.target === lb) lb.classList.remove('open'); });

  var imgs = document.querySelectorAll('.gp-gallery-img');
  for (var g = 0; g < imgs.length; g++) {
    imgs[g].addEventListener('click', function() {
      openLb(this.src, this.alt || 'artwork.png');
    });
  }

  // 离线 Canvas 渲染 1200x630 分享规格卡片 PNG
  var exportBtn = document.getElementById('gp-export-card');
  if (exportBtn) {
    exportBtn.addEventListener('click', function() {
      var metaEl = document.getElementById('gp-card-meta');
      if (!metaEl) return;
      var m = {};
      try { m = JSON.parse(metaEl.textContent || '{}'); } catch (e) { return; }
      var c = document.createElement('canvas');
      c.width = 1200; c.height = 630;
      var ctx = c.getContext('2d');
      var grad = ctx.createLinearGradient(0, 0, 1200, 630);
      grad.addColorStop(0, '#0f172a');
      grad.addColorStop(1, '#1e293b');
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, 1200, 630);

      // 右上角光晕
      var rad = ctx.createRadialGradient(980, 100, 20, 980, 100, 520);
      rad.addColorStop(0, (m.accent || '#3b82f6') + '55');
      rad.addColorStop(1, 'transparent');
      ctx.fillStyle = rad;
      ctx.fillRect(0, 0, 1200, 630);

      // 卡片面板
      ctx.fillStyle = 'rgba(24,27,34,0.88)';
      ctx.strokeStyle = 'rgba(255,255,255,0.14)';
      ctx.lineWidth = 2;
      roundRect(ctx, 42, 42, 1116, 546, 28);
      ctx.fill(); ctx.stroke();

      var coverImg = document.getElementById('gp-cover-img');
      if (coverImg && coverImg.complete && coverImg.naturalWidth > 0) {
        ctx.save();
        roundRect(ctx, 84, 96, 340, 340, 24);
        ctx.clip();
        ctx.drawImage(coverImg, 84, 96, 340, 340);
        ctx.restore();
      } else {
        ctx.fillStyle = m.accent || '#3b82f6';
        roundRect(ctx, 84, 96, 340, 340, 24);
        ctx.fill();
        ctx.fillStyle = '#fff';
        ctx.font = 'bold 64px -apple-system, sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(m.badge || 'GAME', 254, 285);
        ctx.textAlign = 'left';
      }

      // 右侧文字信息
      ctx.fillStyle = '#ffffff';
      ctx.font = 'bold 42px -apple-system, "PingFang SC", sans-serif';
      ctx.fillText((m.title || 'Game Package').slice(0, 28), 466, 148);

      ctx.fillStyle = '#94a3b8';
      ctx.font = '600 22px ui-monospace, Menlo, monospace';
      ctx.fillText(m.contentId || m.titleId || '', 466, 192);

      var specs = [
        ['TITLE ID', m.titleId],
        ['VERSION', m.version],
        ['MIN. SYSTEM', m.firmware],
        ['REGION', m.region],
        ['PACKAGE', m.distribution],
        ['SIZE', m.size]
      ].filter(function(x) { return x[1]; });
      for (var i = 0; i < specs.length; i++) {
        var col = i % 2;
        var row = Math.floor(i / 2);
        var x = 466 + col * 330;
        var y = 258 + row * 82;
        ctx.fillStyle = '#64748b';
        ctx.font = 'bold 16px -apple-system, sans-serif';
        ctx.fillText(specs[i][0], x, y);
        ctx.fillStyle = '#f8fafc';
        ctx.font = 'bold 26px -apple-system, sans-serif';
        ctx.fillText(String(specs[i][1]).slice(0, 22), x, y + 32);
      }

      ctx.fillStyle = '#64748b';
      ctx.font = '600 18px -apple-system, sans-serif';
      ctx.fillText('Generated by AppLook Game Inspector', 84, 540);
      var fname = (m.titleId || 'game') + '-card.png';
      openLb(c.toDataURL('image/png'), fname);
    });
  }

  function roundRect(ctx, x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r);
    ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r);
    ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
  }
})();
"#;
