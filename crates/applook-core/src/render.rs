//! 自适应深浅色 HTML 预览生成器（无需任何 JS，原生支持 macOS QLPreviewProvider 静态 HTML 沙箱）

use crate::model::{ExpireStatus, KeyValue, PackageInfo};

/// 将 PackageInfo 渲染为独立完整的 HTML 文档
pub fn render_package_html(info: &PackageInfo, custom_css: Option<&str>) -> String {
    let mut html = String::with_capacity(16 * 1024);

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

    // 版本号与基础元数据摘要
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
    html.push_str("</div>");

    // 架构与设备标签 pills
    if !info.architectures.is_empty()
        || !info.device_families.is_empty()
        || !info.signature_schemes.is_empty()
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

    // 描述信息
    if let Some(desc) = &info.description {
        html.push_str("<section class=\"card\"><h2>简介</h2><p class=\"desc\">");
        html.push_str(&escape_html(desc));
        html.push_str("</p></section>");
    }

    // 3. Xcode Archive 备注
    if let Some(comment) = &info.archive_comment {
        html.push_str("<section class=\"card\"><h2>Archive Notes</h2><pre class=\"code-block\">");
        html.push_str(&escape_html(comment));
        html.push_str("</pre></section>");
    }

    // 4. Android 组件与分包信息
    if info.activities_count > 0
        || info.services_count > 0
        || info.receivers_count > 0
        || info.providers_count > 0
        || info.launch_activity.is_some()
    {
        html.push_str("<section class=\"card\"><h2>组件概览</h2>");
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
        html.push_str("</section>");
    }

    if !info.split_modules.is_empty() {
        render_list_section(&mut html, "AAB 模块列表", &info.split_modules, true);
    }
    if !info.split_apks.is_empty() {
        render_list_section(&mut html, "内嵌分包文件", &info.split_apks, info.split_apks.len() <= 8);
    }

    // 5. Apple Provisioning Profile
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
            render_collapsible_list(&mut html, &title, &prov.provisioned_devices, prov.provisioned_devices.len() <= 6);
        }
        html.push_str("</section>");
    }

    // 6. 签名与开发者证书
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

    // 7. iTunes Metadata / ATS / Entitlements / Extra Fields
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
        render_kv_section(
            &mut html,
            "App Transport Security",
            &info.transport_security,
            true,
        );
    }

    if !info.extra_fields.is_empty() {
        render_kv_section(&mut html, "附加属性", &info.extra_fields, true);
    }

    // 8. 硬件特性与权限列表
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

    // 9. 文件元信息与语言支持
    html.push_str("<section class=\"card\"><h2>文件信息</h2><table class=\"kv-table compact\">");
    push_tr(&mut html, "类型", &info.kind_label);
    push_tr_code(&mut html, "文件名", &info.file_name);
    push_tr(&mut html, "文件大小", &format!("{} ({} bytes)", info.file_size_human, info.file_size));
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
    html.push_str(" · Cross-platform App Package Inspector</footer>");
    html.push_str("</main></body></html>");
    html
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
  margin: 0;
  padding: 18px;
  background: var(--bg);
  color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  font-size: 13px;
  line-height: 1.5;
}
.container { max-width: 780px; margin: 0 auto; display: flex; flex-direction: column; gap: 12px; }
.hero, .card {
  background: var(--card);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 16px;
}
.hero { display: flex; gap: 18px; align-items: flex-start; }
.icon-wrap { flex: 0 0 auto; }
.app-icon {
  width: 84px; height: 84px; object-fit: contain;
  border-radius: 18px;
  box-shadow: 0 4px 12px rgba(0,0,0,0.18);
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
  margin-top: 3px;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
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
  display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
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

.alert {
  background: var(--alert-bg); border: 1px solid var(--alert-border); color: var(--alert-text);
  border-radius: 10px; padding: 10px 14px; font-weight: 500;
}

.card h2, .card summary {
  margin: 0 0 8px 0; font-size: 12px; font-weight: 700;
  text-transform: uppercase; letter-spacing: 0.6px; color: var(--muted);
}
.card details summary { cursor: pointer; user-select: none; margin-bottom: 0; }
.card details[open] summary { margin-bottom: 10px; }

.stat-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
.stat {
  background: var(--code-bg); border-radius: 8px; padding: 8px; text-align: center;
}
.stat-num { font-size: 16px; font-weight: 700; }
.stat-lbl { font-size: 11px; color: var(--muted); }
.sub-line { margin-top: 10px; font-size: 12px; word-break: break-all; }

.kv-table { width: 100%; border-collapse: collapse; font-size: 12px; }
.kv-table th, .kv-table td {
  text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--border); vertical-align: top;
}
.kv-table tr:last-child th, .kv-table tr:last-child td { border-bottom: none; }
.kv-table th { width: 150px; color: var(--muted); font-weight: 600; white-space: nowrap; }
.kv-table td { word-break: break-all; }
.kv-table.compact th, .kv-table.compact td { padding: 4px 6px; }

.cert-box {
  padding: 10px; border-radius: 8px; background: var(--code-bg); margin-bottom: 8px;
}
.cert-box:last-child { margin-bottom: 0; }
.cert-subject { font-weight: 700; margin-bottom: 6px; word-break: break-word; }

code {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 11.5px;
}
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
