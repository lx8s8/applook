//! 主机游戏包专属高颜值 HTML 预览渲染器（深度参考 Loopayeh/pkg-viewer 布局）
//! - 宽屏双栏（左封面卡 + 右侧多 Tab 工作台，支持一键折叠封面、浅深色左右完全统一）
//! - 内置 5 个离线交互标签页：Info（概览）/ Files（可折叠目录树 + 体积占比 + 图片直览）/ Images（全图画廊 + 批量导出）/ Trophies（分组折叠 + 右侧高清图标预览 + 导出）/ Details（前缀自动折叠分组）
//! - 内置纯离线 Canvas 分享规格卡 PNG 导出（1200x630 玻璃拟态）与摘要/规范文件名一键复制

use std::collections::{BTreeMap, HashMap};

use crate::i18n::Lang;
use crate::model::{format_bytes, GameEntryInfo, GamePackageInfo, KeyValue, PackageInfo, TrophyItem};

/// 当 `info.game` 存在时，渲染主机游戏包专属完整 HTML 页面（完整支持 14 国语言）
pub fn render_game_html(
    info: &PackageInfo,
    game: &GamePackageInfo,
    custom_css: Option<&str>,
    lang: Lang,
) -> String {
    let t = lang.strings();
    let g = lang.game_strings();
    let mut html = String::with_capacity(64 * 1024);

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

    // 主容器（当 Switch 包未经 prod.keys 离线解密且尚未完整落盘缓存时，暴露 Title ID 以触发无阻塞拉取或半截缓存续补）
    html.push_str("<div class=\"gp-shell\" id=\"gp-shell\"");
    let switch_decrypted = info.tech_tags.iter().any(|tag| tag == "prod.keys Decrypted");
    if game.console == "Switch" && !switch_decrypted {
        if let Some(tid) = game.title_id.as_deref() {
            let needs_online_or_resume = info.icon_png_base64.is_none()
                || !crate::switch_cache::is_switch_cache_complete(tid);
            if crate::formats::game_switch::is_switch_title_id(tid) && needs_online_or_resume {
                html.push_str(" data-switch-tid=\"");
                html.push_str(&escape_html(tid));
                html.push_str("\" data-tab-images-label=\"");
                html.push_str(&escape_html(g.tab_images));
                html.push_str("\" data-export-images-label=\"");
                html.push_str(&escape_html(g.btn_export_images));
                html.push('"');
            }
        }
    }
    html.push('>');

    // ==================== 左侧：与主题统一的封面栏 ====================
    html.push_str("<aside class=\"gp-cover-pane ");
    html.push_str(platform_cls);
    html.push_str("\" id=\"gp-cover-pane\">");
    if let Some(bg) = &game.background_png_base64 {
        html.push_str("<div id=\"gp-ambient\" class=\"gp-ambient-bg\" style=\"background-image:url('");
        html.push_str(&data_uri_for_b64(bg));
        html.push_str("')\"></div>");
    } else if let Some(ic) = &info.icon_png_base64 {
        html.push_str("<div id=\"gp-ambient\" class=\"gp-ambient-bg\" style=\"background-image:url('");
        html.push_str(&data_uri_for_b64(ic));
        html.push_str("')\"></div>");
    } else {
        html.push_str("<div id=\"gp-ambient\" class=\"gp-ambient-fallback\"></div>");
    }
    html.push_str("<div class=\"gp-ambient-scrim\"></div>");

    html.push_str("<div class=\"gp-cover-inner\">");
    html.push_str("<div class=\"gp-art-frame\" id=\"gp-art-frame\">");
    if let Some(b64) = &info.icon_png_base64 {
        html.push_str("<img id=\"gp-cover-img\" class=\"gp-cover-img\" alt=\"Game Cover\" src=\"");
        html.push_str(&data_uri_for_b64(b64));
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
    html.push_str("<h1 class=\"gp-title\" id=\"gp-title\">");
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

    // 媒体图按小写文件名建索引，方便 Files 列表直接点击预览图片
    let mut media_index: HashMap<String, usize> = HashMap::new();
    for (idx, m) in game.media_images.iter().enumerate() {
        media_index.insert(m.name.to_ascii_lowercase(), idx);
        if let Some(base) = m.name.rsplit('/').next() {
            media_index.entry(base.to_ascii_lowercase()).or_insert(idx);
        }
    }

    // Tab 导航栏（右侧附带折叠封面开关）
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
    html.push_str("<button type=\"button\" class=\"gp-btn gp-btn-sm gp-cover-toggle\" id=\"gp-toggle-cover\" data-hide=\"");
    html.push_str(&escape_html(g.btn_hide_cover));
    html.push_str("\" data-show=\"");
    html.push_str(&escape_html(g.btn_show_cover));
    html.push_str("\">");
    html.push_str(&escape_html(g.btn_hide_cover));
    html.push_str("</button></nav>");

    // ---------- Tab 1: Info ----------
    html.push_str("<div class=\"gp-tabpanel active\" data-panel=\"info\">");

    if !info.warnings.is_empty() {
        html.push_str("<div class=\"gp-alert\">");
        for w in &info.warnings {
            html.push_str("<div>⚠ ");
            html.push_str(&escape_html(w));
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }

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

    html.push_str("<div class=\"gp-spec-grid\" id=\"gp-spec-grid\">");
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

    // ---------- Tab 2: Files（按目录/系统条目分组折叠 + ID 列 + 体积占比条 + 图片点击直览）----------
    if has_files {
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"files\">");
        html.push_str("<div class=\"gp-filter-bar\">");
        html.push_str("<input type=\"search\" class=\"gp-search\" data-scope=\"files\" placeholder=\"");
        html.push_str(g.ph_filter_files);
        html.push_str("\"/>");
        html.push_str("<span class=\"gp-filter-cnt\" data-cnt=\"files\"></span>");
        html.push_str("<button type=\"button\" class=\"gp-btn gp-btn-sm\" data-fold-scope=\"files\" data-fold=\"open\">");
        html.push_str(&escape_html(g.btn_expand_all));
        html.push_str("</button><button type=\"button\" class=\"gp-btn gp-btn-sm\" data-fold-scope=\"files\" data-fold=\"close\">");
        html.push_str(&escape_html(g.btn_collapse_all));
        html.push_str("</button></div>");

        let has_entry_ids = game.files.iter().any(|f| f.entry_id.is_some());
        let max_file_size = game.files.iter().map(|f| f.size).max().unwrap_or(1).max(1);

        let mut dir_groups: BTreeMap<String, Vec<&GameEntryInfo>> = BTreeMap::new();
        let mut sys_entries: Vec<&GameEntryInfo> = Vec::new();
        for f in game.files.iter().take(500) {
            if f.is_system {
                sys_entries.push(f);
            } else {
                let grp = match f.path.rsplit_once('/') {
                    Some((dir, _)) if !dir.is_empty() => format!("{dir}/"),
                    _ => "/".to_string(),
                };
                dir_groups.entry(grp).or_default().push(f);
            }
        }

        html.push_str("<div class=\"gp-groups-scroll\" data-group-scope=\"files\">");
        for (grp_name, items) in dir_groups {
            let grp_bytes: u64 = items.iter().map(|x| x.size).sum();
            render_file_group(
                &mut html,
                &grp_name,
                &items,
                grp_bytes,
                true,
                has_entry_ids,
                max_file_size,
                &media_index,
                g.col_path,
                g.col_type,
                g.col_size,
            );
        }
        if !sys_entries.is_empty() {
            let sys_bytes: u64 = sys_entries.iter().map(|x| x.size).sum();
            render_file_group(
                &mut html,
                g.lbl_system_entries,
                &sys_entries,
                sys_bytes,
                false,
                has_entry_ids,
                max_file_size,
                &media_index,
                g.col_path,
                g.col_type,
                g.col_size,
            );
        }
        html.push_str("</div>");
        // 独立桌面端内联单文件预览与提取抽屉（默认折叠，由宿主桥接按需展开）
        html.push_str("<div id=\"gp-file-preview\" class=\"gp-file-preview\" hidden>");
        html.push_str("<div class=\"gp-fp-bar\"><code id=\"gp-fp-name\" class=\"gp-fp-name\"></code><span id=\"gp-fp-meta\" class=\"gp-muted\"></span><div class=\"gp-fp-actions\"><button type=\"button\" id=\"gp-fp-extract\" class=\"gp-btn gp-btn-sm\">⬇ Extract</button><button type=\"button\" id=\"gp-fp-close\" class=\"gp-btn gp-btn-sm\">✕</button></div></div>");
        html.push_str("<div id=\"gp-fp-body\" class=\"gp-fp-body\"></div>");
        html.push_str("</div></div>");
    }

    // ---------- Tab 3: Images（高清大图预览 + 尺寸/体积标注 + 批量导出）----------
    if has_images {
        let total_img_bytes: u64 = game.media_images.iter().filter_map(|m| m.size).sum();
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"images\">");
        html.push_str("<div class=\"gp-toolbar-row\"><div class=\"gp-muted\">");
        html.push_str(&format!("{} {}", game.media_images.len(), g.tab_images));
        if total_img_bytes > 0 {
            html.push_str(&format!(" · {}", format_bytes(total_img_bytes)));
        }
        html.push_str("</div><button type=\"button\" class=\"gp-btn gp-btn-sm\" id=\"gp-export-all-imgs\">⬇ ");
        html.push_str(&escape_html(g.btn_export_images));
        html.push_str("</button></div>");
        html.push_str("<div class=\"gp-img-grid\">");
        for (idx, img) in game.media_images.iter().enumerate() {
            html.push_str("<figure class=\"gp-img-card\" data-img-idx=\"");
            html.push_str(&idx.to_string());
            html.push_str("\">");
            html.push_str("<img src=\"");
            html.push_str(&data_uri_for_b64(&img.png_base64));
            html.push_str("\" alt=\"");
            html.push_str(&escape_html(&img.name));
            html.push_str("\" class=\"gp-gallery-img\"/>");
            html.push_str("<figcaption><code>");
            html.push_str(&escape_html(&img.name));
            html.push_str("</code><span>");
            html.push_str(&format!("{} × {}", img.width, img.height));
            if let Some(sh) = &img.size_human {
                html.push_str(" · ");
                html.push_str(&escape_html(sh));
            }
            html.push_str("</span></figcaption></figure>");
        }
        html.push_str("</div></div>");
    }

    // ---------- Tab 4: Trophies（双栏：左侧可分组折叠列表 + 右侧高清封面/选中奖杯大图 + 图标导出）----------
    if let Some(tr) = game.trophies.as_ref().filter(|x| x.total > 0) {
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"trophies\">");
        html.push_str("<div class=\"gp-trophy-bar\">");
        html.push_str("<div class=\"gp-trophy-meta\">");
        html.push_str(&format!("<b>{} {}</b>", tr.total, g.unit_trophies));
        if let Some(fmt) = &tr.format {
            html.push_str(&format!(" <span class=\"gp-codec\">{}</span>", escape_html(fmt)));
        }
        if let Some(np) = &tr.np_comm_id {
            html.push_str(&format!(" <code>{}</code>", escape_html(np)));
        }
        if tr.icon_count > 0 {
            html.push_str(&format!(
                " <span class=\"gp-muted\">icons {}/{}</span>",
                tr.icon_count, tr.total
            ));
        }
        html.push_str("</div><div class=\"gp-trophy-right-tools\"><div class=\"gp-trophy-grades\">");
        if tr.platinum > 0 {
            html.push_str(&format!(
                "<button type=\"button\" class=\"gp-grade-pill tg-plat\" data-grade-filter=\"Platinum\">🏆 {}</button>",
                tr.platinum
            ));
        }
        if tr.gold > 0 {
            html.push_str(&format!(
                "<button type=\"button\" class=\"gp-grade-pill tg-gold\" data-grade-filter=\"Gold\">🥇 {}</button>",
                tr.gold
            ));
        }
        if tr.silver > 0 {
            html.push_str(&format!(
                "<button type=\"button\" class=\"gp-grade-pill tg-silver\" data-grade-filter=\"Silver\">🥈 {}</button>",
                tr.silver
            ));
        }
        if tr.bronze > 0 {
            html.push_str(&format!(
                "<button type=\"button\" class=\"gp-grade-pill tg-bronze\" data-grade-filter=\"Bronze\">🥉 {}</button>",
                tr.bronze
            ));
        }
        html.push_str("</div><button type=\"button\" class=\"gp-btn gp-btn-sm\" id=\"gp-export-trophy-icons\">⬇ ");
        html.push_str(&escape_html(g.btn_save_icons));
        html.push_str("</button></div></div>");

        html.push_str("<div class=\"gp-filter-bar\">");
        html.push_str("<input type=\"search\" class=\"gp-search\" data-scope=\"trophies\" placeholder=\"");
        html.push_str(g.ph_filter_trophies);
        html.push_str("\"/>");
        html.push_str("<span class=\"gp-filter-cnt\" data-cnt=\"trophies\"></span></div>");

        // 按奖杯组归类（本体 0000 vs DLC 0001+）
        let mut trophy_groups: Vec<(String, String, Vec<&TrophyItem>)> = Vec::new();
        for item in &tr.items {
            let gid = item.group_id.as_deref().unwrap_or("0000").to_string();
            let gname = item
                .group_name
                .clone()
                .unwrap_or_else(|| if gid == "0000" { title.to_string() } else { format!("DLC #{gid}") });
            if let Some(existing) = trophy_groups.iter_mut().find(|(k, _, _)| k == &gid) {
                existing.2.push(item);
            } else {
                trophy_groups.push((gid, gname, vec![item]));
            }
        }
        let multi_group = trophy_groups.len() > 1;

        html.push_str("<div class=\"gp-trophy-split\">");
        html.push_str("<div class=\"gp-trophy-list-pane\" data-group-scope=\"trophies\">");
        for (_, gname, items) in &trophy_groups {
            if multi_group {
                html.push_str("<details class=\"gp-group\" open><summary class=\"gp-group-sum\"><span>");
                html.push_str(&escape_html(gname));
                html.push_str("</span><span class=\"gp-group-meta\">");
                html.push_str(&items.len().to_string());
                html.push_str("</span></summary>");
            }
            html.push_str("<table class=\"gp-table gp-trophy-table\" data-list=\"trophies\"><thead><tr><th style=\"width:44px\"></th><th style=\"width:48px\">ID</th><th style=\"width:78px\">");
            html.push_str(g.col_grade);
            html.push_str("</th><th>");
            html.push_str(g.col_name_detail);
            html.push_str("</th></tr></thead><tbody>");
            for item in items {
                let grade_cls = match item.grade.as_str() {
                    "Platinum" => "tg-plat",
                    "Gold" => "tg-gold",
                    "Silver" => "tg-silver",
                    _ => "tg-bronze",
                };
                html.push_str("<tr class=\"gp-tr-row\" data-grade=\"");
                html.push_str(&escape_html(&item.grade));
                html.push_str("\" data-tr-id=\"");
                html.push_str(&escape_html(&item.id));
                html.push_str("\" data-tr-name=\"");
                html.push_str(&escape_html(&item.name));
                html.push_str("\" data-tr-detail=\"");
                html.push_str(&escape_html(item.detail.as_deref().unwrap_or("")));
                html.push_str("\" data-tr-group=\"");
                html.push_str(&escape_html(gname));
                html.push_str("\"><td>");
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
            html.push_str("</tbody></table>");
            if multi_group {
                html.push_str("</details>");
            }
        }
        html.push_str("</div>");

        // 右侧高清奖杯预览栏（对标 PKG Viewer）
        let first_tr = tr.items.first();
        html.push_str("<aside class=\"gp-trophy-preview\" id=\"gp-tr-preview\">");
        if let Some(gicon) = &tr.group_icon_base64 {
            html.push_str("<img class=\"gp-tr-cover-img\" src=\"data:image/png;base64,");
            html.push_str(gicon);
            html.push_str("\" alt=\"Trophy Set\"/>");
        }
        html.push_str("<div class=\"gp-tr-sel-box\">");
        if let Some(first_icon) = first_tr.and_then(|x| x.icon_base64.as_deref()) {
            html.push_str("<img id=\"gp-tr-sel-img\" class=\"gp-tr-sel-img\" src=\"data:image/png;base64,");
            html.push_str(first_icon);
            html.push_str("\" alt=\"Trophy Icon\"/>");
        } else {
            html.push_str("<img id=\"gp-tr-sel-img\" class=\"gp-tr-sel-img\" style=\"display:none\" alt=\"Trophy Icon\"/>");
        }
        html.push_str("<div class=\"gp-tr-sel-title\" id=\"gp-tr-sel-title\">");
        html.push_str(&escape_html(first_tr.map(|x| x.name.as_str()).unwrap_or("")));
        html.push_str("</div><div class=\"gp-tr-sel-meta\" id=\"gp-tr-sel-meta\">");
        if let Some(ft) = first_tr {
            html.push_str(&escape_html(&format!("#{} · {}", ft.id, ft.grade)));
        }
        html.push_str("</div><div class=\"gp-tr-sel-det\" id=\"gp-tr-sel-det\">");
        html.push_str(&escape_html(first_tr.and_then(|x| x.detail.as_deref()).unwrap_or("")));
        html.push_str("</div><button type=\"button\" class=\"gp-btn gp-btn-sm\" id=\"gp-tr-save-one\">");
        html.push_str(g.btn_save_png);
        html.push_str("</button></div></aside>");

        html.push_str("</div></div>");
    }

    // ---------- Tab 5: Details（按前缀自动折叠分组，ageLevel 等超长组默认折叠）----------
    if has_details {
        html.push_str("<div class=\"gp-tabpanel\" data-panel=\"details\">");
        html.push_str("<div class=\"gp-filter-bar\">");
        html.push_str("<input type=\"search\" class=\"gp-search\" data-scope=\"details\" placeholder=\"");
        html.push_str(g.ph_filter_details);
        html.push_str("\"/>");
        html.push_str("<span class=\"gp-filter-cnt\" data-cnt=\"details\"></span>");
        html.push_str("<button type=\"button\" class=\"gp-btn gp-btn-sm\" data-fold-scope=\"details\" data-fold=\"open\">");
        html.push_str(&escape_html(g.btn_expand_all));
        html.push_str("</button><button type=\"button\" class=\"gp-btn gp-btn-sm\" data-fold-scope=\"details\" data-fold=\"close\">");
        html.push_str(&escape_html(g.btn_collapse_all));
        html.push_str("</button></div>");

        let mut param_groups: BTreeMap<String, Vec<&KeyValue>> = BTreeMap::new();
        for kv in &game.raw_params {
            let grp = match kv.key.split_once('.') {
                Some((prefix, _)) if !prefix.is_empty() => prefix.to_string(),
                _ => "General".to_string(),
            };
            param_groups.entry(grp).or_default().push(kv);
        }

        html.push_str("<div class=\"gp-groups-scroll\" data-group-scope=\"details\">");
        // 先展示 General 组，其余按字母序展示；超过 15 条的冗长组（如 ageLevel 68 项）默认折叠
        if let Some(gen_items) = param_groups.remove("General") {
            render_param_group(&mut html, "General", &gen_items, true);
        }
        for (grp_name, items) in param_groups {
            let default_open = items.len() <= 15 && !grp_name.eq_ignore_ascii_case("ageLevel");
            render_param_group(&mut html, &grp_name, &items, default_open);
        }
        html.push_str("</div></div>");
    }

    // 底部状态条
    html.push_str("<footer class=\"gp-statusbar\">");
    html.push_str("<span class=\"gp-dot\" style=\"background:");
    html.push_str(accent_hex);
    html.push_str(";\"></span><span>");
    html.push_str(&escape_html(&build_status_bar_text(info, game)));
    html.push_str("</span><a class=\"gp-brand\" href=\"https://github.com/lx8s8/applook\" target=\"_blank\" rel=\"noopener\">AppLook</a></footer>");

    html.push_str("</section></div>");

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

    html.push_str("<div id=\"gp-lightbox\" class=\"gp-lightbox\"><div class=\"gp-lb-inner\"><div class=\"gp-lb-title\" id=\"gp-lb-title\"></div><img id=\"gp-lb-img\" alt=\"Preview\"/><div class=\"gp-lb-bar\"><button type=\"button\" id=\"gp-lb-prev\" class=\"gp-btn gp-btn-sm\">◀</button><button type=\"button\" id=\"gp-lb-next\" class=\"gp-btn gp-btn-sm\">▶</button><button type=\"button\" id=\"gp-lb-copy\" class=\"gp-btn\">");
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

#[allow(clippy::too_many_arguments)]
fn render_file_group(
    html: &mut String,
    group_label: &str,
    items: &[&GameEntryInfo],
    group_bytes: u64,
    default_open: bool,
    has_entry_ids: bool,
    max_file_size: u64,
    media_index: &HashMap<String, usize>,
    col_path: &str,
    col_type: &str,
    col_size: &str,
) {
    html.push_str("<details class=\"gp-group\"");
    if default_open {
        html.push_str(" open");
    }
    html.push_str("><summary class=\"gp-group-sum\"><span>");
    html.push_str(&escape_html(group_label));
    html.push_str("</span><span class=\"gp-group-meta\">");
    html.push_str(&format!("{} · {}", items.len(), format_bytes(group_bytes)));
    html.push_str("</span></summary>");
    html.push_str("<table class=\"gp-table\" data-list=\"files\"><thead><tr><th>");
    html.push_str(col_path);
    html.push_str("</th>");
    if has_entry_ids {
        html.push_str("<th style=\"width:72px\">ID</th>");
    }
    html.push_str("<th>");
    html.push_str(col_type);
    html.push_str("</th><th class=\"num\" style=\"width:110px\">");
    html.push_str(col_size);
    html.push_str("</th></tr></thead><tbody>");
    for f in items {
        let lower = f.path.to_ascii_lowercase();
        let img_idx = media_index
            .get(&lower)
            .or_else(|| lower.rsplit('/').next().and_then(|b| media_index.get(b)))
            .copied();
        let pct = ((f.size as f64 / max_file_size as f64) * 100.0).clamp(0.0, 100.0);
        html.push_str("<tr class=\"gp-file-row");
        if img_idx.is_some() {
            html.push_str(" gp-file-clickable");
        }
        html.push_str("\" data-entry-path=\"");
        html.push_str(&escape_html(&f.path));
        html.push_str("\" data-entry-size=\"");
        html.push_str(&f.size.to_string());
        html.push('"');
        if let Some(idx) = img_idx {
            html.push_str(&format!(" data-open-img=\"{idx}\""));
        }
        html.push_str("><td><code>");
        html.push_str(&escape_html(&f.path));
        html.push_str("</code>");
        if img_idx.is_some() {
            html.push_str(" <span class=\"gp-preview-pill\">👁</span>");
        }
        html.push_str("</td>");
        if has_entry_ids {
            html.push_str("<td class=\"gp-muted\"><code>");
            if let Some(id) = f.entry_id {
                html.push_str(&format!("{id:#06x}"));
            } else {
                html.push('-');
            }
            html.push_str("</code></td>");
        }
        html.push_str("<td>");
        if let Some(c) = &f.codec {
            html.push_str("<span class=\"gp-codec\">");
            html.push_str(&escape_html(c));
            html.push_str("</span>");
        } else {
            html.push_str("<span class=\"gp-muted\">-</span>");
        }
        html.push_str(&format!(
            "</td><td class=\"num\"><div class=\"gp-sz-cell\"><span class=\"gp-sz-bar\" style=\"width:{pct:.1}%\"></span><span>{}</span></div></td></tr>",
            escape_html(&f.size_human)
        ));
    }
    html.push_str("</tbody></table></details>");
}

fn render_param_group(html: &mut String, group_label: &str, items: &[&KeyValue], default_open: bool) {
    html.push_str("<details class=\"gp-group\"");
    if default_open {
        html.push_str(" open");
    }
    html.push_str("><summary class=\"gp-group-sum\"><span>");
    html.push_str(&escape_html(group_label));
    html.push_str("</span><span class=\"gp-group-meta\">");
    html.push_str(&items.len().to_string());
    html.push_str("</span></summary><table class=\"gp-table\" data-list=\"details\"><thead><tr><th style=\"width:210px\">Key</th><th>Value</th></tr></thead><tbody>");
    for kv in items {
        html.push_str("<tr><td><code>");
        html.push_str(&escape_html(&kv.key));
        html.push_str("</code></td><td class=\"gp-kv-cell\"><code>");
        html.push_str(&escape_html(&kv.value));
        html.push_str("</code><button type=\"button\" class=\"gp-copy-tiny\" data-copy=\"");
        html.push_str(&escape_html(&kv.value));
        html.push_str("\">📋</button></td></tr>");
    }
    html.push_str("</tbody></table></details>");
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

/// 根据 Base64 魔数前缀自动拼装 PNG 或 JPEG Data URI
fn data_uri_for_b64(b64: &str) -> String {
    let mime = if b64.starts_with("/9j/") {
        "image/jpeg"
    } else {
        "image/png"
    };
    format!("data:{mime};base64,{b64}")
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
  --alert-bg: #fff7ed;
  --alert-border: #f59e0b;
  --alert-text: #92400e;
  /* 浅色模式左侧封面栏：柔和浅灰白，与右侧纯白工作台和谐统一 */
  --cover-bg: #f5f7fb;
  --cover-text: #141821;
  --cover-muted: #5a6577;
  --cover-pill-bg: rgba(20, 24, 33, 0.06);
  --cover-pill-border: rgba(20, 24, 33, 0.13);
  --cover-scrim: linear-gradient(180deg, rgba(245,247,251,0.78) 0%, rgba(245,247,251,0.96) 100%);
  --cover-ambient-filter: blur(26px) saturate(1.15) opacity(0.30);
  --cover-shadow: 0 10px 26px rgba(15,23,42,0.16), 0 0 0 1px rgba(15,23,42,0.08);
  --title-shadow: none;
  --row-sel: rgba(37, 99, 235, 0.10);
  --sz-bar-bg: rgba(37, 99, 235, 0.12);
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
    --cover-bg: #141720;
    --cover-text: #f8fafc;
    --cover-muted: rgba(226,232,240,0.72);
    --cover-pill-bg: rgba(255,255,255,0.10);
    --cover-pill-border: rgba(255,255,255,0.16);
    --cover-scrim: linear-gradient(180deg, rgba(16,19,26,0.42) 0%, rgba(16,19,26,0.88) 100%);
    --cover-ambient-filter: blur(22px) saturate(1.25) brightness(0.50);
    --cover-shadow: 0 14px 32px rgba(0,0,0,0.52), 0 0 0 1px rgba(255,255,255,0.14);
    --title-shadow: 0 1px 6px rgba(0,0,0,0.45);
    --row-sel: rgba(59, 130, 246, 0.22);
    --sz-bar-bg: rgba(59, 130, 246, 0.22);
  }
}
* { box-sizing: border-box; }
html { height: 100%; color-scheme: light dark; background: var(--surface); }
body {
  height: 100%; margin: 0; padding: 0; overflow: hidden;
  background: var(--surface); color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  font-size: 13px; line-height: 1.48;
}
.gp-shell {
  width: 100%; height: 100vh; max-width: none; margin: 0;
  display: grid; grid-template-columns: 252px minmax(0, 1fr);
  background: var(--surface); overflow: hidden;
}
.gp-shell.cover-collapsed { grid-template-columns: minmax(0, 1fr); }
.gp-shell.cover-collapsed .gp-cover-pane { display: none; }
@media (max-width: 680px) {
  html, body { height: auto; overflow-y: auto; }
  .gp-shell { height: auto; min-height: 100vh; grid-template-columns: 1fr; overflow: visible; }
}

/* 左侧封面栏（浅深色与右侧完全统一） */
.gp-cover-pane {
  position: relative; overflow: hidden; height: 100%;
  display: flex; flex-direction: column; justify-content: center;
  padding: 20px 18px; border-right: 1px solid var(--border);
  color: var(--cover-text); background: var(--cover-bg);
  contain: layout paint style; transform: translateZ(0);
}
@media (max-width: 680px) {
  .gp-cover-pane { height: auto; border-right: none; border-bottom: 1px solid var(--border); }
}
.gp-ambient-bg {
  position: absolute; inset: -24px;
  background-size: cover; background-position: center;
  filter: var(--cover-ambient-filter);
  transform: scale(1.12) translateZ(0);
  will-change: transform; backface-visibility: hidden; pointer-events: none;
}
.gp-ambient-fallback {
  position: absolute; inset: 0; opacity: 0.14;
  background: radial-gradient(circle at 30% 20%, var(--accent), transparent 72%);
}
.gp-ambient-scrim { position: absolute; inset: 0; background: var(--cover-scrim); }
.gp-cover-inner {
  position: relative; z-index: 2;
  display: flex; flex-direction: column; align-items: center; gap: 14px;
}
.gp-art-frame {
  width: 210px; height: 210px; border-radius: 18px; overflow: hidden;
  box-shadow: var(--cover-shadow); background: var(--code-bg);
}
.gp-cover-img { width: 100%; height: 100%; object-fit: cover; display: block; }
.gp-cover-fallback {
  width: 100%; height: 100%; display: flex; align-items: center; justify-content: center;
  font-size: 32px; font-weight: 800; letter-spacing: 1px; color: #fff;
}
.gp-title-block { width: 100%; display: flex; align-items: flex-start; gap: 8px; }
.gp-fmt-tag {
  flex: 0 0 auto; margin-top: 2px; padding: 2px 7px; border-radius: 6px;
  font-size: 11px; font-weight: 800; color: #fff; letter-spacing: 0.4px; background: #2563eb;
}
.gp-fmt-tag.gp-switch { background: #e11d48; }
.gp-fmt-tag.gp-wiiu { background: #009ac7; }
.gp-fmt-tag.gp-xbox { background: #16a34a; }
.gp-fmt-tag.gp-ps3 { background: #6366f1; }
.gp-fmt-tag.gp-ps2 { background: #1e40af; }
.gp-title {
  margin: 0; font-size: 16px; font-weight: 800; line-height: 1.3;
  color: var(--cover-text); word-break: break-word; text-shadow: var(--title-shadow);
}
.gp-filename {
  width: 100%; font-size: 11px; color: var(--cover-muted);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
.gp-left-pills { width: 100%; display: flex; flex-wrap: wrap; gap: 6px; }
.gp-mini-pill {
  padding: 2px 8px; border-radius: 6px; font-size: 11px; font-weight: 600;
  background: var(--cover-pill-bg); border: 1px solid var(--cover-pill-border);
  color: var(--cover-text);
}

/* 右侧多 Tab 工作台 */
.gp-main-pane {
  display: flex; flex-direction: column; min-width: 0; height: 100%; min-height: 0;
  overflow: hidden; background: var(--surface);
}
.gp-tabbar {
  flex: 0 0 auto; display: flex; align-items: center; gap: 4px;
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
  border-color: var(--border); box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
}
.gp-tab-cnt {
  font-size: 10.5px; font-weight: 700; padding: 0 6px; border-radius: 999px;
  background: var(--code-bg); color: var(--muted);
}
.gp-cover-toggle { margin-left: auto; flex: 0 0 auto; }

.gp-tabpanel {
  display: none; padding: 11px 16px;
  flex: 1 1 auto; min-height: 0; overflow-y: auto; scrollbar-gutter: stable;
}
.gp-tabpanel.active { display: flex; flex-direction: column; gap: 9px; }

.gp-alert {
  background: var(--alert-bg); border: 1px solid var(--alert-border);
  color: var(--alert-text); border-radius: 9px; padding: 9px 12px;
  font-size: 12px; font-weight: 600;
}
.gp-id-bar {
  display: flex; align-items: center; gap: 10px; padding: 8px 11px; border-radius: 9px;
  background: var(--code-bg); border: 1px solid var(--border);
}
.gp-id-lbl { font-size: 10.5px; font-weight: 700; color: var(--muted); letter-spacing: 0.5px; flex: 0 0 auto; }
.gp-id-val {
  flex: 1 1 auto; min-width: 0; font-size: 12.5px; font-weight: 700; color: var(--text);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

.gp-spec-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 7px 16px; }
@media (max-width: 520px) { .gp-spec-grid { grid-template-columns: 1fr; } }
.gp-spec { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
.gp-spec-k { font-size: 10.5px; font-weight: 700; color: var(--muted); letter-spacing: 0.5px; text-transform: uppercase; }
.gp-spec-v { font-size: 13.5px; font-weight: 700; color: var(--text); word-break: break-word; }

.gp-badge-row { display: flex; flex-wrap: wrap; gap: 7px; padding-top: 2px; }
.gp-chip {
  display: inline-flex; align-items: center; padding: 3px 10px; border-radius: 999px;
  font-size: 11.5px; font-weight: 700; letter-spacing: 0.1px;
}
.gp-chip-platform { background: #e2e8f0; color: #0f172a; }
@media (prefers-color-scheme: dark) { .gp-chip-platform { background: #e5e7eb; color: #111827; } }
.gp-chip-region { background: #e06c75; color: #fff; }
.gp-chip-size { background: var(--surface-2); color: var(--text); border: 1px solid var(--border); }
.gp-chip-type { background: #22c55e; color: #052e16; }
.gp-chip-ofc { background: #10b981; color: #fff; }
.gp-chip-fpkg { background: #3b82f6; color: #fff; }
.gp-chip-trophy { background: #f59e0b; color: #451a03; }

.gp-breakdown { padding: 10px 12px; border-radius: 10px; background: var(--surface-2); border: 1px solid var(--border); }
.gp-sec-head {
  display: flex; justify-content: space-between; font-size: 11px; font-weight: 700;
  color: var(--muted); margin-bottom: 6px; letter-spacing: 0.4px;
}
.gp-size-bar { display: flex; height: 8px; border-radius: 999px; overflow: hidden; background: var(--code-bg); gap: 1px; }
.gp-size-legend { display: flex; flex-wrap: wrap; gap: 6px 12px; margin-top: 7px; font-size: 11px; color: var(--muted); }
.gp-size-legend span { display: inline-flex; align-items: center; gap: 4px; }
.gp-size-legend i { width: 7px; height: 7px; border-radius: 50%; display: inline-block; }
.gp-size-legend b { color: var(--text); }

.gp-actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: auto; padding-top: 6px; }
.gp-btn {
  appearance: none; border: 1px solid var(--border);
  background: var(--surface-2); color: var(--text);
  border-radius: 8px; padding: 6px 12px; font-size: 12px; font-weight: 600;
  cursor: pointer; font-family: inherit; text-decoration: none;
  display: inline-flex; align-items: center; gap: 5px;
  transition: border-color 0.14s ease, background 0.14s ease;
}
.gp-btn:hover { border-color: var(--accent); }
.gp-btn-sm { padding: 3px 9px; font-size: 11.5px; }
.gp-btn-primary { background: var(--accent); border-color: var(--accent); color: #fff; }
.gp-btn-primary:hover { filter: brightness(1.08); }
.gp-btn.copied { border-color: #22c55e; color: #22c55e; }
.gp-rename-hint { font-size: 11.5px; color: var(--muted); display: flex; align-items: baseline; gap: 6px; flex-wrap: wrap; }
.gp-rename-hint code {
  background: var(--code-bg); padding: 2px 7px; border-radius: 5px; color: var(--text);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 11px; word-break: break-all;
}

/* 搜索栏、折叠分组与表格 */
.gp-filter-bar { display: flex; align-items: center; gap: 7px; flex-wrap: wrap; }
.gp-toolbar-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.gp-search {
  flex: 1 1 180px; padding: 6px 10px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--code-bg); color: var(--text);
  font-size: 12px; outline: none; font-family: inherit;
}
.gp-search:focus { border-color: var(--accent); }
.gp-filter-cnt { font-size: 11px; color: var(--muted); white-space: nowrap; }

.gp-groups-scroll {
  flex: 1 1 auto; min-height: 160px; overflow-y: auto;
  display: flex; flex-direction: column; gap: 8px;
}
.gp-group {
  border: 1px solid var(--border); border-radius: 9px; overflow: hidden;
  background: var(--surface);
}
.gp-group-sum {
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
  padding: 7px 11px; background: var(--surface-2); color: var(--text);
  font-size: 12px; font-weight: 700; cursor: pointer; user-select: none; list-style: none;
}
.gp-group-sum::before { content: "▸ "; color: var(--muted); margin-right: 4px; display: inline-block; transition: transform .12s; }
.gp-group[open] > .gp-group-sum::before { content: "▾ "; }
.gp-group-meta { font-size: 11px; color: var(--muted); font-family: ui-monospace, Menlo, Consolas, monospace; font-weight: 600; }

.gp-table { width: 100%; border-collapse: collapse; font-size: 12px; }
.gp-table thead th {
  background: var(--surface-2); color: var(--muted);
  text-align: left; padding: 6px 9px; font-size: 11px; font-weight: 700;
  border-top: 1px solid var(--border); border-bottom: 1px solid var(--border);
}
.gp-table td { padding: 5px 9px; border-bottom: 1px solid var(--border); vertical-align: middle; word-break: break-word; }
.gp-table tr:last-child td { border-bottom: none; }
.gp-table .num { text-align: right; white-space: nowrap; font-family: ui-monospace, Menlo, Consolas, monospace; }
.gp-file-clickable { cursor: pointer; }
.gp-file-clickable:hover td { background: var(--row-sel); }
.gp-preview-pill { font-size: 11px; opacity: 0.72; }
.gp-sz-cell { position: relative; display: flex; justify-content: flex-end; align-items: center; padding: 1px 4px; }
.gp-sz-bar { position: absolute; right: 0; top: 0; bottom: 0; background: var(--sz-bar-bg); border-radius: 4px; pointer-events: none; }
.gp-sz-cell span:last-child { position: relative; z-index: 1; }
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
.gp-img-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(195px, 1fr)); gap: 12px; }
.gp-img-card {
  margin: 0; border: 1px solid var(--border); border-radius: 10px;
  overflow: hidden; background: var(--surface-2); cursor: pointer;
  transition: border-color .15s, transform .15s;
}
.gp-img-card:hover { border-color: var(--accent); transform: translateY(-1px); }
.gp-gallery-img { width: 100%; height: 138px; object-fit: contain; background: var(--code-bg); display: block; }
.gp-img-card figcaption {
  padding: 6px 9px; display: flex; justify-content: space-between; align-items: center; gap: 6px;
  font-size: 11px; color: var(--muted);
}
.gp-img-card figcaption code { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text); }

/* 奖杯双栏工作台 */
.gp-trophy-bar {
  display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px;
  padding: 9px 12px; border-radius: 9px; background: var(--surface-2); border: 1px solid var(--border);
}
.gp-trophy-meta { display: flex; align-items: center; gap: 8px; font-size: 12.5px; flex-wrap: wrap; }
.gp-trophy-right-tools { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.gp-trophy-grades { display: flex; gap: 5px; }
.gp-grade-pill {
  appearance: none; border: 1px solid var(--border); background: var(--surface);
  border-radius: 999px; padding: 2px 8px; font-size: 11.5px; font-weight: 700; cursor: pointer;
}
.gp-grade-pill.active { border-color: var(--accent); background: var(--row-sel); }
.tg-plat { color: #3b82f6; }
.tg-gold { color: #d97706; }
.tg-silver { color: #64748b; }
.tg-bronze { color: #b45309; }

.gp-trophy-split {
  flex: 1 1 auto; min-height: 200px;
  display: grid; grid-template-columns: minmax(0, 1fr) 224px; gap: 10px; overflow: hidden;
}
@media (max-width: 760px) {
  .gp-trophy-split { grid-template-columns: 1fr; overflow: visible; }
}
.gp-trophy-list-pane {
  overflow-y: auto; display: flex; flex-direction: column; gap: 8px;
  border: 1px solid var(--border); border-radius: 9px; padding: 4px;
}
.gp-tr-row { cursor: pointer; }
.gp-tr-row:hover td, .gp-tr-row.selected td { background: var(--row-sel); }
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
  background: rgba(139,92,246,0.16); color: #8b5cf6; border: 1px solid rgba(139,92,246,0.35);
}
.gp-trophy-preview {
  display: flex; flex-direction: column; align-items: center; gap: 10px;
  padding: 12px; border: 1px solid var(--border); border-radius: 9px;
  background: var(--surface-2); overflow-y: auto; text-align: center;
}
.gp-tr-cover-img { width: 120px; height: 120px; border-radius: 12px; object-fit: cover; box-shadow: var(--cover-shadow); }
.gp-tr-sel-box { display: flex; flex-direction: column; align-items: center; gap: 6px; width: 100%; }
.gp-tr-sel-img { width: 132px; height: 132px; border-radius: 12px; object-fit: contain; background: var(--code-bg); padding: 4px; }
.gp-tr-sel-title { font-size: 13px; font-weight: 800; color: var(--text); word-break: break-word; }
.gp-tr-sel-meta { font-size: 11px; color: var(--muted); font-family: ui-monospace, Menlo, Consolas, monospace; }
.gp-tr-sel-det { font-size: 11.5px; color: var(--muted); line-height: 1.45; word-break: break-word; }

/* 底部状态栏 */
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
.gp-lb-title { font-size: 12px; font-weight: 700; color: var(--muted); font-family: ui-monospace, Menlo, Consolas, monospace; }
.gp-lb-inner img { max-width: 86vw; max-height: 70vh; object-fit: contain; border-radius: 8px; }
.gp-lb-bar { display: flex; justify-content: flex-end; align-items: center; gap: 8px; }
.gp-file-row.gp-has-host { cursor: pointer; }
.gp-file-row.selected td { background: var(--row-sel); }
.gp-file-preview {
  flex: 0 0 auto; max-height: 44%; min-height: 150px;
  display: flex; flex-direction: column; gap: 6px;
  border: 1px solid var(--border); border-radius: 10px;
  background: var(--surface-2); padding: 8px 10px; overflow: hidden;
}
.gp-file-preview[hidden] { display: none; }
.gp-fp-bar { display: flex; align-items: center; gap: 8px; flex: 0 0 auto; }
.gp-fp-name {
  font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 12px; font-weight: 700;
  color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.gp-fp-actions { margin-left: auto; display: flex; gap: 6px; flex: 0 0 auto; }
.gp-fp-body {
  flex: 1 1 auto; min-height: 0; overflow: auto;
  border-radius: 7px; background: var(--code-bg); padding: 8px 10px;
}
.gp-fp-pre {
  margin: 0; font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 11.5px;
  line-height: 1.45; white-space: pre-wrap; word-break: break-all; color: var(--text);
}
.gp-fp-img { max-width: 100%; max-height: 220px; object-fit: contain; display: block; margin: 0 auto; border-radius: 6px; }
"#;

const GAME_UI_JS: &str = r#"
(function() {
  // 1. Tab 切换（实时查询 DOM 以兼容动态注入的 Switch 图集标签页）
  function switchTab(target) {
    var allTabs = document.querySelectorAll('.gp-tab');
    var allPanels = document.querySelectorAll('.gp-tabpanel');
    for (var j = 0; j < allTabs.length; j++) {
      allTabs[j].classList.toggle('active', allTabs[j].getAttribute('data-tab') === target);
    }
    for (var k = 0; k < allPanels.length; k++) {
      allPanels[k].classList.toggle('active', allPanels[k].getAttribute('data-panel') === target);
    }
  }
  var tabs = document.querySelectorAll('.gp-tab');
  for (var i = 0; i < tabs.length; i++) {
    tabs[i].addEventListener('click', function() {
      switchTab(this.getAttribute('data-tab'));
    });
  }

  // 2. 折叠/展开左侧封面栏
  var toggleCoverBtn = document.getElementById('gp-toggle-cover');
  var shell = document.getElementById('gp-shell');
  if (toggleCoverBtn && shell) {
    toggleCoverBtn.addEventListener('click', function() {
      var collapsed = shell.classList.toggle('cover-collapsed');
      toggleCoverBtn.textContent = collapsed
        ? (toggleCoverBtn.getAttribute('data-show') || 'Show cover')
        : (toggleCoverBtn.getAttribute('data-hide') || 'Hide cover');
    });
  }

  // 3. 全部展开 / 全部折叠
  var foldBtns = document.querySelectorAll('[data-fold-scope]');
  for (var fb = 0; fb < foldBtns.length; fb++) {
    foldBtns[fb].addEventListener('click', function() {
      var scope = this.getAttribute('data-fold-scope');
      var open = this.getAttribute('data-fold') === 'open';
      var host = document.querySelector('[data-group-scope="' + scope + '"]');
      if (!host) return;
      var ds = host.querySelectorAll('details.gp-group');
      for (var d = 0; d < ds.length; d++) ds[d].open = open;
    });
  }

  // 4. 一键复制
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

  // 5. 搜索与等级过滤（匹配时自动展开对应折叠分组）
  var activeGrade = '';
  function applyScopeFilter(scope) {
    var searchEl = document.querySelector('.gp-search[data-scope="' + scope + '"]');
    var q = searchEl ? searchEl.value.trim().toLowerCase() : '';
    var tables = document.querySelectorAll('[data-list="' + scope + '"]');
    var shown = 0, total = 0;
    for (var ti = 0; ti < tables.length; ti++) {
      var rows = tables[ti].querySelectorAll('tbody tr');
      var tblShown = 0;
      for (var r = 0; r < rows.length; r++) {
        total++;
        var okQ = !q || (rows[r].textContent || '').toLowerCase().indexOf(q) !== -1;
        var okG = (scope !== 'trophies') || !activeGrade || rows[r].getAttribute('data-grade') === activeGrade;
        var ok = okQ && okG;
        rows[r].style.display = ok ? '' : 'none';
        if (ok) { shown++; tblShown++; }
      }
      var det = tables[ti].closest ? tables[ti].closest('details.gp-group') : null;
      if (det && (q || (scope === 'trophies' && activeGrade))) {
        det.style.display = tblShown > 0 ? '' : 'none';
        if (tblShown > 0) det.open = true;
      } else if (det) {
        det.style.display = '';
      }
    }
    var cnt = document.querySelector('[data-cnt="' + scope + '"]');
    if (cnt) cnt.textContent = (q || (scope === 'trophies' && activeGrade)) ? (shown + ' / ' + total) : '';
  }

  var searches = document.querySelectorAll('.gp-search');
  for (var s = 0; s < searches.length; s++) {
    searches[s].addEventListener('input', function() {
      applyScopeFilter(this.getAttribute('data-scope'));
    });
  }
  var gradePills = document.querySelectorAll('.gp-grade-pill');
  for (var gp = 0; gp < gradePills.length; gp++) {
    gradePills[gp].addEventListener('click', function() {
      var g = this.getAttribute('data-grade-filter') || '';
      activeGrade = (activeGrade === g) ? '' : g;
      for (var x = 0; x < gradePills.length; x++) {
        gradePills[x].classList.toggle('active', gradePills[x].getAttribute('data-grade-filter') === activeGrade);
      }
      applyScopeFilter('trophies');
    });
  }

  // 6. 奖杯选中同步右侧预览面板 + 单个/全部图标导出
  var trRows = document.querySelectorAll('.gp-tr-row');
  var selImg = document.getElementById('gp-tr-sel-img');
  var selTitle = document.getElementById('gp-tr-sel-title');
  var selMeta = document.getElementById('gp-tr-sel-meta');
  var selDet = document.getElementById('gp-tr-sel-det');
  var selSaveBtn = document.getElementById('gp-tr-save-one');
  var selectedTrophyDataUrl = selImg ? selImg.src : '';
  var selectedTrophyFile = 'trop0000.png';

  function selectTrophyRow(row) {
    for (var i = 0; i < trRows.length; i++) trRows[i].classList.remove('selected');
    row.classList.add('selected');
    var im = row.querySelector('.gp-tr-icon');
    var tid = row.getAttribute('data-tr-id') || '0000';
    var tname = row.getAttribute('data-tr-name') || '';
    var tgrade = row.getAttribute('data-grade') || '';
    var tdet = row.getAttribute('data-tr-detail') || '';
    selectedTrophyFile = 'trop' + tid + '.png';
    if (selImg) {
      if (im && im.src) {
        selImg.src = im.src;
        selImg.style.display = '';
        selectedTrophyDataUrl = im.src;
      } else {
        selImg.style.display = 'none';
        selectedTrophyDataUrl = '';
      }
    }
    if (selTitle) selTitle.textContent = tname;
    if (selMeta) selMeta.textContent = '#' + tid + ' · ' + tgrade;
    if (selDet) selDet.textContent = tdet;
  }
  for (var trI = 0; trI < trRows.length; trI++) {
    trRows[trI].addEventListener('click', function() { selectTrophyRow(this); });
  }
  if (trRows.length > 0) trRows[0].classList.add('selected');

  // 7. Lightbox 大图预览 & 原生保存/导出桥接（同时兼容 macOS WKWebView 与 Windows WebView2）
  var lb = document.getElementById('gp-lightbox');
  var lbTitle = document.getElementById('gp-lb-title');
  var lbImg = document.getElementById('gp-lb-img');
  var lbDl = document.getElementById('gp-lb-dl');
  var lbCopy = document.getElementById('gp-lb-copy');
  var lbPrev = document.getElementById('gp-lb-prev');
  var lbNext = document.getElementById('gp-lb-next');
  var lbClose = document.getElementById('gp-lb-close');
  var galleryImgs = Array.prototype.slice.call(document.querySelectorAll('.gp-gallery-img'));
  var currentLbIdx = -1;
  var currentCardDataUrl = '';
  var currentCardName = 'applook-card.png';

  function openLb(dataUrl, fileName, idx) {
    currentLbIdx = (typeof idx === 'number') ? idx : -1;
    currentCardDataUrl = dataUrl;
    currentCardName = fileName || 'applook-card.png';
    lbImg.src = dataUrl;
    if (lbTitle) lbTitle.textContent = currentCardName;
    lbDl.href = dataUrl;
    lbDl.setAttribute('download', currentCardName);
    if (lbPrev) lbPrev.style.display = (currentLbIdx >= 0 && galleryImgs.length > 1) ? '' : 'none';
    if (lbNext) lbNext.style.display = (currentLbIdx >= 0 && galleryImgs.length > 1) ? '' : 'none';
    lb.classList.add('open');
  }
  // 7.0 统一跨平台前端↔宿主消息桥（兼容 Windows WebView2、macOS WKWebView 与 Linux 本地回环工作台）
  var isWinHost = !!(window.chrome && window.chrome.webview && window.chrome.webview.postMessage);
  var isMacHost = !!(window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.applookHost);
  var isMacLegacyCard = !!(window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.applookCard);
  var isMacLegacySwitch = !!(window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.applookSwitch);
  var isLinuxHost = (window.location.protocol === 'http:')
    && (window.location.hostname === '127.0.0.1' || window.location.hostname === 'localhost')
    && /\/preview$/.test(window.location.pathname || '');
  var hasDesktopHost = isWinHost || isMacHost || isLinuxHost;

  function buildLinuxEndpoint(rel) {
    var qs = window.location.search || '';
    var m = qs.match(/[?&]i=(\d+)/);
    var idxSuffix = m ? ('&i=' + m[1]) : '';
    if (rel.indexOf('?') >= 0) return rel + idxSuffix;
    return m ? (rel + '?i=' + m[1]) : rel;
  }

  function handleLinuxHostMessage(type, payload) {
    if (type === 'applook:fetch_switch_meta' && typeof fetch === 'function') {
      fetch(buildLinuxEndpoint('api/switch-meta?tid=' + encodeURIComponent(payload.titleId || '')))
        .then(function(r) { return r.ok ? r.json() : null; })
        .then(function(j) { if (j && window.__applookApplySwitchMeta) window.__applookApplySwitchMeta(j); })
        .catch(function() {});
      return true;
    }
    if (type === 'applook:preview_entry' && typeof fetch === 'function') {
      fetch(buildLinuxEndpoint('api/entry-preview'), {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ entryPath: payload.entryPath || '' })
      })
        .then(function(r) { return r.ok ? r.json() : null; })
        .then(function(j) { if (j && window.__applookShowEntryPreview) window.__applookShowEntryPreview(j); })
        .catch(function() {});
      return true;
    }
    if (type === 'applook:extract_entry') {
      window.location.href = buildLinuxEndpoint('api/entry-download?entry=' + encodeURIComponent(payload.entryPath || ''));
      return true;
    }
    return false;
  }

  var AppLookHost = {
    post: function(type, payload) {
      var data = payload || {};
      var msg = { type: type };
      for (var k in data) {
        if (Object.prototype.hasOwnProperty.call(data, k)) msg[k] = data[k];
      }
      if (isWinHost) {
        window.chrome.webview.postMessage(JSON.stringify(msg));
        return true;
      }
      if (isMacHost) {
        window.webkit.messageHandlers.applookHost.postMessage(msg);
        return true;
      }
      if (type === 'applook:card' && isMacLegacyCard) {
        window.webkit.messageHandlers.applookCard.postMessage(data);
        return true;
      }
      if (type === 'applook:fetch_switch_meta' && isMacLegacySwitch) {
        window.webkit.messageHandlers.applookSwitch.postMessage(data);
        return true;
      }
      if (isLinuxHost) {
        return handleLinuxHostMessage(type, data);
      }
      return false;
    }
  };
  window.AppLookHost = AppLookHost;

  function postToNativeCard(action, dataUrl, fileName) {
    var url = dataUrl || currentCardDataUrl;
    var fname = fileName || currentCardName;
    var b64 = (url || '').replace(/^data:image\/[^;]+;base64,/, '');
    return AppLookHost.post('applook:card', {
      action: action,
      filename: fname,
      base64: b64
    });
  }
  function triggerDownload(dataUrl, fileName) {
    if (!dataUrl) return;
    if (postToNativeCard('save', dataUrl, fileName)) return;
    var a = document.createElement('a');
    a.href = dataUrl;
    a.download = fileName || 'image.png';
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
  }

  if (lbDl) {
    lbDl.addEventListener('click', function(ev) {
      if (postToNativeCard('save')) ev.preventDefault();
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
  if (lbPrev) lbPrev.addEventListener('click', function() {
    if (currentLbIdx < 0 || galleryImgs.length < 2) return;
    var ni = (currentLbIdx - 1 + galleryImgs.length) % galleryImgs.length;
    openLb(galleryImgs[ni].src, galleryImgs[ni].alt || 'artwork.png', ni);
  });
  if (lbNext) lbNext.addEventListener('click', function() {
    if (currentLbIdx < 0 || galleryImgs.length < 2) return;
    var ni = (currentLbIdx + 1) % galleryImgs.length;
    openLb(galleryImgs[ni].src, galleryImgs[ni].alt || 'artwork.png', ni);
  });
  if (lbClose) lbClose.addEventListener('click', function() { lb.classList.remove('open'); });
  if (lb) lb.addEventListener('click', function(e) { if (e.target === lb) lb.classList.remove('open'); });

  for (var gi = 0; gi < galleryImgs.length; gi++) {
    (function(idx) {
      galleryImgs[idx].addEventListener('click', function() {
        openLb(this.src, this.alt || 'artwork.png', idx);
      });
    })(gi);
  }
  // Files 列表中图片条目点击直接打开 Lightbox 预览
  var fileClicks = document.querySelectorAll('[data-open-img]');
  for (var fc = 0; fc < fileClicks.length; fc++) {
    fileClicks[fc].addEventListener('click', function() {
      var idx = parseInt(this.getAttribute('data-open-img') || '-1', 10);
      if (idx >= 0 && galleryImgs[idx]) {
        openLb(galleryImgs[idx].src, galleryImgs[idx].alt || 'artwork.png', idx);
      }
    });
  }

  // 单个奖杯图标保存 & 批量导出全部图片/奖杯图标
  if (selSaveBtn) {
    selSaveBtn.addEventListener('click', function() {
      if (selectedTrophyDataUrl) triggerDownload(selectedTrophyDataUrl, selectedTrophyFile);
    });
  }
  var exportAllImgsBtn = document.getElementById('gp-export-all-imgs');
  if (exportAllImgsBtn) {
    exportAllImgsBtn.addEventListener('click', function() {
      if (AppLookHost.post('applook:export_images')) return;
      for (var i = 0; i < galleryImgs.length; i++) {
        triggerDownload(galleryImgs[i].src, galleryImgs[i].alt || ('image_' + i + '.png'));
      }
    });
  }
  var exportTrIconsBtn = document.getElementById('gp-export-trophy-icons');
  if (exportTrIconsBtn) {
    exportTrIconsBtn.addEventListener('click', function() {
      if (AppLookHost.post('applook:export_trophy_icons')) return;
      var trImgs = document.querySelectorAll('.gp-tr-row');
      for (var i = 0; i < trImgs.length; i++) {
        var im = trImgs[i].querySelector('.gp-tr-icon');
        if (im && im.src) {
          var tid = trImgs[i].getAttribute('data-tr-id') || String(i);
          triggerDownload(im.src, 'trop' + tid + '.png');
        }
      }
    });
  }

  // 7.5 独立桌面端文件条目在线预览与原始单文件提取桥接（Windows / macOS / Linux 三端统一）
  var fpBox = document.getElementById('gp-file-preview');
  var fpName = document.getElementById('gp-fp-name');
  var fpMeta = document.getElementById('gp-fp-meta');
  var fpBody = document.getElementById('gp-fp-body');
  var fpExtract = document.getElementById('gp-fp-extract');
  var fpClose = document.getElementById('gp-fp-close');
  var currentPreviewEntry = '';
  if (fpClose && fpBox) {
    fpClose.addEventListener('click', function() { fpBox.hidden = true; });
  }
  if (fpExtract) {
    fpExtract.addEventListener('click', function() {
      if (!currentPreviewEntry || !hasDesktopHost) return;
      AppLookHost.post('applook:extract_entry', { entryPath: currentPreviewEntry });
    });
  }
  window.__applookShowEntryPreview = function(payload) {
    if (!payload || !fpBox || !fpBody) return;
    currentPreviewEntry = payload.path || currentPreviewEntry;
    if (fpName) fpName.textContent = currentPreviewEntry;
    if (fpMeta) fpMeta.textContent = payload.meta || '';
    fpBody.innerHTML = '';
    if (payload.kind === 'image' && payload.dataUrl) {
      var im = document.createElement('img');
      im.className = 'gp-fp-img';
      im.src = payload.dataUrl;
      im.alt = currentPreviewEntry;
      fpBody.appendChild(im);
    } else {
      var pre = document.createElement('pre');
      pre.className = 'gp-fp-pre';
      pre.textContent = payload.content || '';
      fpBody.appendChild(pre);
    }
    fpBox.hidden = false;
  };
  if (hasDesktopHost) {
    var allFileRows = document.querySelectorAll('.gp-file-row');
    for (var fr = 0; fr < allFileRows.length; fr++) {
      allFileRows[fr].classList.add('gp-has-host');
      allFileRows[fr].addEventListener('click', function() {
        if (this.hasAttribute('data-open-img')) return;
        var entryPath = this.getAttribute('data-entry-path') || '';
        if (!entryPath) return;
        for (var r2 = 0; r2 < allFileRows.length; r2++) allFileRows[r2].classList.remove('selected');
        this.classList.add('selected');
        currentPreviewEntry = entryPath;
        if (fpName) fpName.textContent = entryPath;
        if (fpMeta) fpMeta.textContent = '…';
        if (fpBody) {
          fpBody.innerHTML = '';
          var loading = document.createElement('pre');
          loading.className = 'gp-fp-pre';
          loading.textContent = 'Loading preview…';
          fpBody.appendChild(loading);
        }
        if (fpBox) fpBox.hidden = false;
        AppLookHost.post('applook:preview_entry', {
          entryPath: entryPath,
          size: parseInt(this.getAttribute('data-entry-size') || '0', 10)
        });
      });
    }
  }

  // 8. 离线 Canvas 渲染 1200x630 分享规格卡片 PNG（带跨域画布兜底防报错）
  var exportBtn = document.getElementById('gp-export-card');
  if (exportBtn) {
    exportBtn.addEventListener('click', function() {
      var metaEl = document.getElementById('gp-card-meta');
      if (!metaEl) return;
      var m = {};
      try { m = JSON.parse(metaEl.textContent || '{}'); } catch (e) { return; }
      // 同步界面可能已动态更新的正式游戏标题
      var liveTitleEl = document.getElementById('gp-title');
      if (liveTitleEl && liveTitleEl.textContent) m.title = liveTitleEl.textContent.trim();

      function renderCard(useCover) {
        var c = document.createElement('canvas');
        c.width = 1200; c.height = 630;
        var ctx = c.getContext('2d');
        var grad = ctx.createLinearGradient(0, 0, 1200, 630);
        grad.addColorStop(0, '#0f172a');
        grad.addColorStop(1, '#1e293b');
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, 1200, 630);

        var rad = ctx.createRadialGradient(980, 100, 20, 980, 100, 520);
        rad.addColorStop(0, (m.accent || '#3b82f6') + '55');
        rad.addColorStop(1, 'transparent');
        ctx.fillStyle = rad;
        ctx.fillRect(0, 0, 1200, 630);

        ctx.fillStyle = 'rgba(24,27,34,0.88)';
        ctx.strokeStyle = 'rgba(255,255,255,0.14)';
        ctx.lineWidth = 2;
        roundRect(ctx, 42, 42, 1116, 546, 28);
        ctx.fill(); ctx.stroke();

        var coverImg = useCover ? document.getElementById('gp-cover-img') : null;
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
        return c.toDataURL('image/png');
      }

      var fname = (m.titleId || 'game') + '-card.png';
      var outUrl = '';
      try {
        outUrl = renderCard(true);
      } catch (taintErr) {
        // 远程无 CORS 封面导致画布受污染时降级使用矢量徽章底卡导出
        try { outUrl = renderCard(false); } catch (e2) { return; }
      }
      openLb(outUrl, fname, -1);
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

  // 9. Switch 无 prod.keys 时的渐进式在线封面与官方元数据补齐（兼容 macOS/Linux 无 CORS 源与多候选 ID）
  function deriveSwitchBaseTids(tid) {
    if (!tid || tid.length !== 16) return [];
    var up = tid.toUpperCase();
    var prefix = up.slice(0, 12);
    var last4 = parseInt(up.slice(12), 16);
    if (isNaN(last4)) return [up];
    var low = last4 & 0xFFF;
    if (low === 0x000) return [up];
    if (low === 0x800) {
      var baseUpd = prefix + ((last4 & 0xF000) >>> 0).toString(16).padStart(4, '0').toUpperCase();
      return [baseUpd, up];
    }
    var aligned = last4 & 0xF000;
    var list = [];
    if (aligned >= 0x1000) {
      list.push(prefix + ((aligned - 0x1000) >>> 0).toString(16).padStart(4, '0').toUpperCase());
    }
    list.push(prefix + aligned.toString(16).padStart(4, '0').toUpperCase());
    list.push(up);
    return list;
  }

  function safeCssUrl(u) {
    return String(u || '').replace(/["\\\r\n]/g, '');
  }

  function applySwitchOnlineData(data) {
    if (!data) return;
    var coverSrc = data.iconDataUrl || data.iconUrl || '';
    if (coverSrc) {
      var artFrame = document.getElementById('gp-art-frame');
      if (artFrame) {
        artFrame.innerHTML = '';
        var im = document.createElement('img');
        im.id = 'gp-cover-img';
        im.className = 'gp-cover-img';
        im.alt = 'Game Cover';
        // 仅对明确支持 CORS 的 api.nlib.cc 开启 anonymous，避免 tinfoil.media 无 CORS 头导致封面加载被拦截
        if (coverSrc.indexOf('https://api.nlib.cc/') === 0) im.crossOrigin = 'anonymous';
        im.src = coverSrc;
        artFrame.appendChild(im);
      }
      var amb = document.getElementById('gp-ambient');
      if (amb) {
        amb.className = 'gp-ambient-bg';
        amb.style.backgroundImage = 'url("' + safeCssUrl(data.bannerDataUrl || coverSrc) + '")';
      }
    }
    if (data.name) {
      var titleEl = document.getElementById('gp-title');
      if (titleEl) titleEl.textContent = data.name;
    }
    var specGrid = document.getElementById('gp-spec-grid');
    if (specGrid) {
      var existing = {};
      var ks = specGrid.querySelectorAll('.gp-spec-k');
      for (var i = 0; i < ks.length; i++) existing[ks[i].textContent.trim().toUpperCase()] = true;
      function appendSpec(k, v) {
        if (!v || existing[k]) return;
        existing[k] = true;
        var d = document.createElement('div');
        d.className = 'gp-spec';
        var dk = document.createElement('div');
        dk.className = 'gp-spec-k';
        dk.textContent = k;
        var dv = document.createElement('div');
        dv.className = 'gp-spec-v';
        dv.textContent = v;
        d.appendChild(dk);
        d.appendChild(dv);
        specGrid.appendChild(d);
      }
      appendSpec('PUBLISHER', data.publisher);
      appendSpec('RELEASED', data.releaseDate);
      if (data.languages && data.languages.length) appendSpec('LANGUAGES', String(data.languages.length) + ' (' + data.languages.join(', ') + ')');
      if (data.categories && data.categories.length) appendSpec('GENRE', data.categories.join(' / '));
    }
    var imgs = data.images || [];
    if (imgs.length > 0) {
      var tabbar = document.querySelector('.gp-tabbar');
      var mainPane = document.querySelector('.gp-main-pane');
      var toggleBtn = document.getElementById('gp-toggle-cover');
      var statusBar = document.querySelector('.gp-statusbar');
      var tabLabel = (shell && shell.getAttribute('data-tab-images-label')) || 'Images';
      var expLabel = (shell && shell.getAttribute('data-export-images-label')) || 'Export All';
      var panel = document.querySelector('[data-panel="images"]');
      var tabBtn = document.querySelector('.gp-tab[data-tab="images"]');
      if (!panel && tabbar && mainPane) {
        tabBtn = document.createElement('button');
        tabBtn.type = 'button';
        tabBtn.setAttribute('role', 'tab');
        tabBtn.className = 'gp-tab';
        tabBtn.setAttribute('data-tab', 'images');
        // 使用纯 DOM 节点拼装按钮文案与计数徽章，避免 innerHTML 拼接
        tabBtn.appendChild(document.createTextNode(tabLabel));
        var badgeSpan = document.createElement('span');
        badgeSpan.className = 'gp-tab-cnt';
        badgeSpan.textContent = String(imgs.length);
        tabBtn.appendChild(badgeSpan);
        tabBtn.addEventListener('click', function() { switchTab('images'); });
        if (toggleBtn) tabbar.insertBefore(tabBtn, toggleBtn);
        else tabbar.appendChild(tabBtn);

        panel = document.createElement('div');
        panel.className = 'gp-tabpanel';
        panel.setAttribute('data-panel', 'images');

        var bar = document.createElement('div');
        bar.className = 'gp-toolbar-row';
        var cntDiv = document.createElement('div');
        cntDiv.className = 'gp-muted gp-dyn-img-cnt';
        cntDiv.textContent = imgs.length + ' ' + tabLabel;
        var expBtn = document.createElement('button');
        expBtn.type = 'button';
        expBtn.className = 'gp-btn gp-btn-sm';
        expBtn.textContent = '⬇ ' + expLabel;
        expBtn.addEventListener('click', function() {
          if (AppLookHost.post('applook:export_images')) return;
          for (var k = 0; k < galleryImgs.length; k++) triggerDownload(galleryImgs[k].src, galleryImgs[k].alt || ('switch_' + k + '.jpg'));
        });
        bar.appendChild(cntDiv);
        bar.appendChild(expBtn);
        panel.appendChild(bar);

        var newGrid = document.createElement('div');
        newGrid.className = 'gp-img-grid';
        panel.appendChild(newGrid);
        if (statusBar) mainPane.insertBefore(panel, statusBar);
        else mainPane.appendChild(panel);
      }
      if (panel) {
        var grid = panel.querySelector('.gp-img-grid');
        if (grid) {
          var seenNames = {};
          var existingAlts = grid.querySelectorAll('.gp-gallery-img');
          for (var ea = 0; ea < existingAlts.length; ea++) seenNames[(existingAlts[ea].alt || '').toLowerCase()] = true;
          for (var j = 0; j < imgs.length; j++) {
            var nm = imgs[j].name || ('artwork_' + j + '.jpg');
            if (seenNames[nm.toLowerCase()]) continue;
            seenNames[nm.toLowerCase()] = true;
            (function(item, fileName) {
              var fig = document.createElement('figure');
              fig.className = 'gp-img-card';
              var im = document.createElement('img');
              im.className = 'gp-gallery-img';
              im.src = item.src;
              im.alt = fileName;
              var cap = document.createElement('figcaption');
              var cd = document.createElement('code');
              cd.textContent = fileName;
              var sp = document.createElement('span');
              sp.textContent = item.meta || '';
              cap.appendChild(cd);
              cap.appendChild(sp);
              fig.appendChild(im);
              fig.appendChild(cap);
              grid.appendChild(fig);
              var gIdx = galleryImgs.length;
              galleryImgs.push(im);
              im.addEventListener('click', function() { openLb(this.src, this.alt || 'artwork.jpg', gIdx); });
            })(imgs[j], nm);
          }
          var totalNow = grid.querySelectorAll('.gp-gallery-img').length;
          if (tabBtn) {
            var cntSpan = tabBtn.querySelector('.gp-tab-cnt');
            if (cntSpan) cntSpan.textContent = String(totalNow);
          }
          var dynCnt = panel.querySelector('.gp-dyn-img-cnt');
          if (dynCnt) dynCnt.textContent = totalNow + ' ' + tabLabel;
        }
      }
    }
  }
  window.__applookApplySwitchMeta = applySwitchOnlineData;

  var switchTid = shell ? shell.getAttribute('data-switch-tid') : '';
  if (switchTid && switchTid.length === 16) {
    if (AppLookHost.post('applook:fetch_switch_meta', { titleId: switchTid })) {
      // 已交由当前桌面宿主（Windows / macOS / Linux）统一处理并持久化落盘
    } else if (typeof fetch === 'function') {
      // 纯静态导出 HTML（无宿主环境）：按多候选本体 ID 前端直连兜底，优先使用支持 CORS 的 nlib 图标以便分享卡导出
      var cands = deriveSwitchBaseTids(switchTid);
      var resolvedCoverUrl = '';
      function probeCoverAt(idx) {
        if (idx >= cands.length) return;
        var tidC = cands[idx];
        var nlibIcon = 'https://api.nlib.cc/nx/' + tidC + '/icon';
        var tinfoilIcon = 'https://tinfoil.media/ti/' + tidC + '/512/512/';
        var im1 = new Image();
        im1.crossOrigin = 'anonymous';
        im1.onload = function() {
          resolvedCoverUrl = nlibIcon;
          applySwitchOnlineData({ iconUrl: nlibIcon });
        };
        im1.onerror = function() {
          var im2 = new Image();
          im2.onload = function() {
            resolvedCoverUrl = tinfoilIcon;
            applySwitchOnlineData({ iconUrl: tinfoilIcon });
          };
          im2.onerror = function() { probeCoverAt(idx + 1); };
          im2.src = tinfoilIcon;
        };
        im1.src = nlibIcon;
      }
      probeCoverAt(0);

      function fetchMetaAt(idx) {
        if (idx >= cands.length) return;
        var tidC = cands[idx];
        var ctrl = typeof AbortController === 'function' ? new AbortController() : null;
        var timer = ctrl ? setTimeout(function() { try { ctrl.abort(); } catch (e) {} }, 6000) : null;
        fetch('https://api.nlib.cc/nx/' + tidC, ctrl ? { signal: ctrl.signal } : undefined)
          .then(function(r) { return r.ok ? r.json() : null; })
          .then(function(j) {
            if (timer) clearTimeout(timer);
            if (!j || !j.name) { fetchMetaAt(idx + 1); return; }
            var coverForGallery = resolvedCoverUrl || ('https://api.nlib.cc/nx/' + tidC + '/icon');
            var imgs = [{ name: 'cover.jpg', src: coverForGallery, meta: 'eShop Icon' }];
            if (j.banner) imgs.push({ name: 'banner.jpg', src: j.banner.replace(/^http:/, 'https:'), meta: 'eShop Banner' });
            if (j.screens && j.screens.screenshots && j.screens.screenshots.length) {
              for (var s = 0; s < Math.min(4, j.screens.screenshots.length); s++) {
                imgs.push({ name: 'screen_' + (s + 1) + '.jpg', src: j.screens.screenshots[s].replace(/^http:/, 'https:'), meta: 'Screenshot #' + (s + 1) });
              }
            }
            var uniqLangs = [];
            if (Array.isArray(j.languages)) {
              for (var l = 0; l < j.languages.length; l++) {
                if (j.languages[l] && uniqLangs.indexOf(j.languages[l]) < 0) uniqLangs.push(j.languages[l]);
              }
            }
            applySwitchOnlineData({
              name: j.name || '',
              publisher: j.publisher || '',
              releaseDate: j.releaseDate || '',
              languages: uniqLangs,
              categories: Array.isArray(j.category) ? j.category : [],
              images: imgs
            });
          })
          .catch(function() {
            if (timer) clearTimeout(timer);
            fetchMetaAt(idx + 1);
          });
      }
      fetchMetaAt(0);
    }
  }
})();
"#;
