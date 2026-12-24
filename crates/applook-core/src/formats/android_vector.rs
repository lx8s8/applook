//! Android Adaptive Icon 前景+背景合成与 VectorDrawable (`<vector>`) -> SVG / PNG 渲染器
//! 兼容 APK (二进制 AXML) 与 AAB (Protobuf XML)，并复用 `resvg` 将纯矢量图标高质量光栅化为 256×256 PNG。

use std::collections::HashMap;
use std::io::Cursor;

use image::{imageops::FilterType, DynamicImage, ImageFormat, Rgba, RgbaImage};

use super::android_axml::AxmlEvent;
use super::android_proto::ProtoXmlElement;

/// 统一的轻量 XML 节点树（屏蔽 AXML 与 Protobuf XML 差异）
#[derive(Debug, Clone, Default)]
pub struct VecXmlNode {
    pub name: String,
    pub attrs: HashMap<String, String>,
    pub children: Vec<VecXmlNode>,
}

/// 单个图层解析结果（既可用于 Adaptive Icon 的 background，也可用于 foreground 或独立图标）
#[derive(Debug, Clone)]
pub enum IconLayer {
    /// 栅格图像原始字节（PNG / WebP / JPEG）
    Raster(Vec<u8>),
    /// 纯色（ARGB 32-bit，如 0xFF1E88E5）
    Color(u32),
    /// 矢量 XML 已转换为完整 SVG 文本（内含 viewBox）
    Svg(String),
}

/// 将 AXML 事件流构建为嵌套节点树
pub fn tree_from_axml(events: &[AxmlEvent]) -> Option<VecXmlNode> {
    let mut stack: Vec<VecXmlNode> = Vec::new();
    let mut root: Option<VecXmlNode> = None;

    for ev in events {
        match ev {
            AxmlEvent::StartElement { name, attrs } => {
                stack.push(VecXmlNode {
                    name: name.clone(),
                    attrs: attrs.clone(),
                    children: Vec::new(),
                });
            }
            AxmlEvent::EndElement { .. } => {
                if let Some(node) = stack.pop() {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    } else {
                        root = Some(node);
                    }
                }
            }
        }
    }
    root.or_else(|| stack.into_iter().next())
}

/// 将 AAB ProtoXmlElement 转换为统一节点树
pub fn tree_from_proto(elem: &ProtoXmlElement) -> VecXmlNode {
    VecXmlNode {
        name: elem.name.clone(),
        attrs: elem.attrs.clone(),
        children: elem.children.iter().map(tree_from_proto).collect(),
    }
}

/// 将 Android `<vector>` 或 `<shape>` XML 转为标准 `<svg>`（支持 `<group>` / `<path>` / `<gradient>` / 资源色反查）
pub fn vector_xml_to_svg<F>(root: &VecXmlNode, resolve_color: &F) -> Option<String>
where
    F: Fn(&str) -> Option<u32>,
{
    match root.name.as_str() {
        "vector" => {
            let vw = parse_float(root.attrs.get("viewportWidth"))
                .or_else(|| parse_float(root.attrs.get("width")))
                .unwrap_or(108.0);
            let vh = parse_float(root.attrs.get("viewportHeight"))
                .or_else(|| parse_float(root.attrs.get("height")))
                .unwrap_or(108.0);
            if vw <= 0.0 || vh <= 0.0 {
                return None;
            }
            let mut defs = String::new();
            let mut body = String::new();
            let mut grad_seq = 0usize;
            for child in &root.children {
                emit_svg_node(child, resolve_color, &mut defs, &mut body, &mut grad_seq);
            }
            if body.is_empty() {
                return None;
            }
            let defs_block = if defs.is_empty() {
                String::new()
            } else {
                format!("<defs>{defs}</defs>")
            };
            Some(format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vw} {vh}" width="256" height="256">{defs_block}{body}</svg>"#
            ))
        }
        "shape" => shape_xml_to_svg(root, resolve_color),
        _ => None,
    }
}

fn shape_xml_to_svg<F>(root: &VecXmlNode, resolve_color: &F) -> Option<String>
where
    F: Fn(&str) -> Option<u32>,
{
    for child in &root.children {
        if child.name == "solid" {
            if let Some(c) = child
                .attrs
                .get("color")
                .and_then(|s| parse_argb(s, resolve_color))
            {
                let (hex, alpha) = argb_to_svg_color(c);
                return Some(format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 108 108" width="256" height="256"><rect width="108" height="108" fill="{hex}" fill-opacity="{alpha:.3}"/></svg>"#
                ));
            }
        }
        if child.name == "gradient" {
            let start = child
                .attrs
                .get("startColor")
                .and_then(|s| parse_argb(s, resolve_color));
            let end = child
                .attrs
                .get("endColor")
                .and_then(|s| parse_argb(s, resolve_color));
            if let (Some(sc), Some(ec)) = (start, end) {
                let (sh, sa) = argb_to_svg_color(sc);
                let (eh, ea) = argb_to_svg_color(ec);
                return Some(format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 108 108" width="256" height="256"><defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="{sh}" stop-opacity="{sa:.3}"/><stop offset="100%" stop-color="{eh}" stop-opacity="{ea:.3}"/></linearGradient></defs><rect width="108" height="108" fill="url(#bg)"/></svg>"#
                ));
            }
        }
    }
    None
}

fn emit_svg_node<F>(
    node: &VecXmlNode,
    resolve_color: &F,
    defs: &mut String,
    body: &mut String,
    grad_seq: &mut usize,
) where
    F: Fn(&str) -> Option<u32>,
{
    match node.name.as_str() {
        "group" => {
            let tf = build_group_transform(&node.attrs);
            if tf.is_empty() {
                body.push_str("<g>");
            } else {
                body.push_str(&format!(r#"<g transform="{tf}">"#));
            }
            for c in &node.children {
                emit_svg_node(c, resolve_color, defs, body, grad_seq);
            }
            body.push_str("</g>");
        }
        "path" => {
            let Some(d) = node.attrs.get("pathData").filter(|s| !s.is_empty()) else {
                return;
            };
            // 检查是否内嵌 aapt:attr gradient 渐变
            let mut fill_attr = String::from("none");
            let mut fill_opacity = parse_float(node.attrs.get("fillAlpha")).unwrap_or(1.0);

            if let Some(grad_id) = extract_inline_gradient(node, resolve_color, defs, grad_seq) {
                fill_attr = format!("url(#{grad_id})");
            } else if let Some(fc_str) = node.attrs.get("fillColor") {
                if let Some(argb) = parse_argb(fc_str, resolve_color) {
                    let (hex, a) = argb_to_svg_color(argb);
                    fill_attr = hex;
                    fill_opacity *= a;
                }
            }

            let mut stroke_extra = String::new();
            if let Some(sc_str) = node.attrs.get("strokeColor") {
                if let Some(argb) = parse_argb(sc_str, resolve_color) {
                    let (hex, a) = argb_to_svg_color(argb);
                    let sw = parse_float(node.attrs.get("strokeWidth")).unwrap_or(1.0);
                    let sa = parse_float(node.attrs.get("strokeAlpha")).unwrap_or(1.0) * a;
                    stroke_extra.push_str(&format!(
                        r#" stroke="{hex}" stroke-width="{sw}" stroke-opacity="{sa:.3}""#
                    ));
                    if let Some(cap) = map_line_cap(node.attrs.get("strokeLineCap")) {
                        stroke_extra.push_str(&format!(r#" stroke-linecap="{cap}""#));
                    }
                    if let Some(join) = map_line_join(node.attrs.get("strokeLineJoin")) {
                        stroke_extra.push_str(&format!(r#" stroke-linejoin="{join}""#));
                    }
                }
            }

            let fill_rule = match node.attrs.get("fillType").map(String::as_str) {
                Some("evenOdd") | Some("1") => r#" fill-rule="evenodd""#,
                _ => "",
            };

            let escaped_d = d.replace('"', "");
            body.push_str(&format!(
                r#"<path d="{escaped_d}" fill="{fill_attr}" fill-opacity="{fill_opacity:.3}"{fill_rule}{stroke_extra}/>"#
            ));
        }
        _ => {}
    }
}

fn extract_inline_gradient<F>(
    path_node: &VecXmlNode,
    resolve_color: &F,
    defs: &mut String,
    grad_seq: &mut usize,
) -> Option<String>
where
    F: Fn(&str) -> Option<u32>,
{
    let grad = find_child_recursive(path_node, "gradient")?;
    *grad_seq += 1;
    let id = format!("g{}", *grad_seq);

    let gtype = grad.attrs.get("type").map(String::as_str).unwrap_or("0");
    let mut stops = String::new();
    for item in &grad.children {
        if item.name == "item" {
            if let Some(col) = item
                .attrs
                .get("color")
                .and_then(|s| parse_argb(s, resolve_color))
            {
                let off = parse_float(item.attrs.get("offset")).unwrap_or(0.0);
                let (hex, a) = argb_to_svg_color(col);
                stops.push_str(&format!(
                    r#"<stop offset="{off}" stop-color="{hex}" stop-opacity="{a:.3}"/>"#
                ));
            }
        }
    }
    if stops.is_empty() {
        let sc = grad
            .attrs
            .get("startColor")
            .and_then(|s| parse_argb(s, resolve_color));
        let ec = grad
            .attrs
            .get("endColor")
            .and_then(|s| parse_argb(s, resolve_color));
        if let (Some(sc), Some(ec)) = (sc, ec) {
            let (sh, sa) = argb_to_svg_color(sc);
            let (eh, ea) = argb_to_svg_color(ec);
            stops.push_str(&format!(
                r#"<stop offset="0" stop-color="{sh}" stop-opacity="{sa:.3}"/><stop offset="1" stop-color="{eh}" stop-opacity="{ea:.3}"/>"#
            ));
        }
    }
    if stops.is_empty() {
        return None;
    }

    if gtype == "radial" || gtype == "1" {
        let cx = parse_float(grad.attrs.get("centerX")).unwrap_or(54.0);
        let cy = parse_float(grad.attrs.get("centerY")).unwrap_or(54.0);
        let r = parse_float(grad.attrs.get("gradientRadius")).unwrap_or(54.0);
        defs.push_str(&format!(
            r#"<radialGradient id="{id}" gradientUnits="userSpaceOnUse" cx="{cx}" cy="{cy}" r="{r}">{stops}</radialGradient>"#
        ));
    } else {
        let x1 = parse_float(grad.attrs.get("startX")).unwrap_or(0.0);
        let y1 = parse_float(grad.attrs.get("startY")).unwrap_or(0.0);
        let x2 = parse_float(grad.attrs.get("endX")).unwrap_or(108.0);
        let y2 = parse_float(grad.attrs.get("endY")).unwrap_or(108.0);
        defs.push_str(&format!(
            r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">{stops}</linearGradient>"#
        ));
    }
    Some(id)
}

fn find_child_recursive<'a>(node: &'a VecXmlNode, name: &str) -> Option<&'a VecXmlNode> {
    for c in &node.children {
        if c.name == name {
            return Some(c);
        }
        if let Some(found) = find_child_recursive(c, name) {
            return Some(found);
        }
    }
    None
}

fn build_group_transform(attrs: &HashMap<String, String>) -> String {
    let tx = parse_float(attrs.get("translateX")).unwrap_or(0.0);
    let ty = parse_float(attrs.get("translateY")).unwrap_or(0.0);
    let px = parse_float(attrs.get("pivotX")).unwrap_or(0.0);
    let py = parse_float(attrs.get("pivotY")).unwrap_or(0.0);
    let rot = parse_float(attrs.get("rotation")).unwrap_or(0.0);
    let sx = parse_float(attrs.get("scaleX")).unwrap_or(1.0);
    let sy = parse_float(attrs.get("scaleY")).unwrap_or(1.0);

    let mut ops = Vec::new();
    if tx != 0.0 || ty != 0.0 {
        ops.push(format!("translate({tx} {ty})"));
    }
    if px != 0.0 || py != 0.0 {
        ops.push(format!("translate({px} {py})"));
    }
    if rot != 0.0 {
        ops.push(format!("rotate({rot})"));
    }
    if sx != 1.0 || sy != 1.0 {
        ops.push(format!("scale({sx} {sy})"));
    }
    if px != 0.0 || py != 0.0 {
        ops.push(format!("translate({} {})", -px, -py));
    }
    ops.join(" ")
}

/// 用 resvg 将 SVG 文本光栅化为指定尺寸的 RGBA 图像
pub fn rasterize_svg_to_rgba(svg: &str, size: u32) -> Option<RgbaImage> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(svg, &opt).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let orig = tree.size();
    if orig.width() <= 0.0 || orig.height() <= 0.0 {
        return None;
    }
    let sx = size as f32 / orig.width();
    let sy = size as f32 / orig.height();
    let scale = sx.min(sy);
    let dx = (size as f32 - orig.width() * scale) * 0.5;
    let dy = (size as f32 - orig.height() * scale) * 0.5;
    let tf = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(dx, dy);
    resvg::render(&tree, tf, &mut pixmap.as_mut());

    // tiny-skia 输出预乘 RGBA，反预乘为标准 RGBA
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for px in pixmap.data().chunks_exact(4) {
        let a = px[3];
        if a == 0 {
            rgba.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
        } else {
            let a32 = a as u32;
            let r = ((px[0] as u32 * 255 + a32 / 2) / a32).min(255) as u8;
            let g = ((px[1] as u32 * 255 + a32 / 2) / a32).min(255) as u8;
            let b = ((px[2] as u32 * 255 + a32 / 2) / a32).min(255) as u8;
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    RgbaImage::from_raw(size, size, rgba)
}

/// 将 Adaptive Icon 的 background + foreground 合成标准 256×256 PNG（并尽可能输出无损 SVG）
pub fn composite_adaptive_icon(
    background: Option<IconLayer>,
    foreground: Option<IconLayer>,
) -> Option<(Vec<u8>, Option<String>)> {
    if background.is_none() && foreground.is_none() {
        return None;
    }

    // 在 324×324 (3×108dp) 画布上先完整叠加背景和前景，再按 Android Launcher 视口居中裁切，缩放至 256×256
    const FULL: u32 = 324;
    let mut canvas = RgbaImage::from_pixel(FULL, FULL, Rgba([0, 0, 0, 0]));

    if let Some(ref bg) = background {
        if let Some(img) = layer_to_rgba(bg, FULL) {
            alpha_over(&mut canvas, &img);
        }
    }

    let mut fg_has_adaptive_padding = false;
    if let Some(ref fg) = foreground {
        if let Some(img) = layer_to_rgba(fg, FULL) {
            fg_has_adaptive_padding = has_outer_transparent_margin(&img);
            alpha_over(&mut canvas, &img);
        }
    }

    // 标准 Adaptive Icon 108dp 画布的安全区为中央 72dp（居中裁切 18dp 留白，这里取 15% 留白即 70% 居中区域，既饱满又不削切边角）
    let final_img = if fg_has_adaptive_padding || (background.is_some() && foreground.is_some()) {
        let inset = (FULL as f32 * 0.148) as u32; // ~48px on 324 -> 228x228 central viewport
        let crop_side = FULL - inset * 2;
        let cropped = DynamicImage::ImageRgba8(canvas).crop_imm(inset, inset, crop_side, crop_side);
        cropped.resize_exact(256, 256, FilterType::Lanczos3)
    } else {
        DynamicImage::ImageRgba8(canvas).resize_exact(256, 256, FilterType::Lanczos3)
    };

    let mut png = Cursor::new(Vec::new());
    final_img.write_to(&mut png, ImageFormat::Png).ok()?;

    // 如果前景是纯 SVG 且背景是纯色，顺带生成一个轻量的纯 SVG 字符串供 HTML 无损渲染
    let svg_out = match (&background, &foreground) {
        (Some(IconLayer::Color(c)), Some(IconLayer::Svg(fg_svg))) => {
            let (hex, a) = argb_to_svg_color(*c);
            Some(fg_svg.replacen(
                ">",
                &format!(
                    r#"><rect width="100%" height="100%" fill="{hex}" fill-opacity="{a:.3}"/>"#
                ),
                1,
            ))
        }
        (None, Some(IconLayer::Svg(fg_svg))) => Some(fg_svg.clone()),
        _ => None,
    };

    Some((png.into_inner(), svg_out))
}

/// 将单个 SVG 矢量直接光栅化为 256×256 PNG
pub fn rasterize_svg_to_png(svg: &str, size: u32) -> Option<Vec<u8>> {
    let img = rasterize_svg_to_rgba(svg, size)?;
    let mut out = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(img)
        .write_to(&mut out, ImageFormat::Png)
        .ok()?;
    Some(out.into_inner())
}

fn layer_to_rgba(layer: &IconLayer, size: u32) -> Option<RgbaImage> {
    match layer {
        IconLayer::Color(argb) => {
            let a = ((*argb >> 24) & 0xFF) as u8;
            let r = ((*argb >> 16) & 0xFF) as u8;
            let g = ((*argb >> 8) & 0xFF) as u8;
            let b = (*argb & 0xFF) as u8;
            Some(RgbaImage::from_pixel(size, size, Rgba([r, g, b, a])))
        }
        IconLayer::Raster(bytes) => {
            let img = image::load_from_memory(bytes).ok()?;
            Some(img.resize_exact(size, size, FilterType::Lanczos3).to_rgba8())
        }
        IconLayer::Svg(svg) => rasterize_svg_to_rgba(svg, size),
    }
}

fn alpha_over(dst: &mut RgbaImage, src: &RgbaImage) {
    for (d, s) in dst.pixels_mut().zip(src.pixels()) {
        let sa = s[3] as f32 / 255.0;
        if sa <= 0.0 {
            continue;
        }
        if sa >= 1.0 {
            *d = *s;
            continue;
        }
        let da = d[3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.0 {
            continue;
        }
        for c in 0..3 {
            let val = (s[c] as f32 * sa + d[c] as f32 * da * (1.0 - sa)) / out_a;
            d[c] = val.round().clamp(0.0, 255.0) as u8;
        }
        d[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    }
}

/// 检测前景图层外圈 12% 区域是否基本为透明（判断其是否为规范的 108dp Adaptive Foreground）
fn has_outer_transparent_margin(img: &RgbaImage) -> bool {
    let w = img.width();
    let h = img.height();
    let border = (w as f32 * 0.12) as u32;
    let mut total = 0u32;
    let mut transparent = 0u32;
    for y in (0..h).step_by(4) {
        for x in (0..w).step_by(4) {
            if x < border || x >= w - border || y < border || y >= h - border {
                total += 1;
                if img.get_pixel(x, y)[3] < 16 {
                    transparent += 1;
                }
            }
        }
    }
    total > 0 && (transparent as f32 / total as f32) > 0.85
}

pub fn parse_argb<F>(raw: &str, resolve_color: &F) -> Option<u32>
where
    F: Fn(&str) -> Option<u32>,
{
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        return parse_hex_color(hex);
    }
    if s.starts_with('@') {
        return resolve_color(s);
    }
    None
}

pub fn parse_hex_color(hex: &str) -> Option<u32> {
    let h = hex.trim();
    match h.len() {
        8 => u32::from_str_radix(h, 16).ok(),
        6 => u32::from_str_radix(h, 16).ok().map(|rgb| 0xFF00_0000 | rgb),
        4 => {
            let v = u32::from_str_radix(h, 16).ok()?;
            let a = ((v >> 12) & 0xF) * 0x11;
            let r = ((v >> 8) & 0xF) * 0x11;
            let g = ((v >> 4) & 0xF) * 0x11;
            let b = (v & 0xF) * 0x11;
            Some((a << 24) | (r << 16) | (g << 8) | b)
        }
        3 => {
            let v = u32::from_str_radix(h, 16).ok()?;
            let r = ((v >> 8) & 0xF) * 0x11;
            let g = ((v >> 4) & 0xF) * 0x11;
            let b = (v & 0xF) * 0x11;
            Some(0xFF00_0000 | (r << 16) | (g << 8) | b)
        }
        _ => None,
    }
}

fn argb_to_svg_color(argb: u32) -> (String, f32) {
    let a = ((argb >> 24) & 0xFF) as f32 / 255.0;
    let rgb = argb & 0x00FF_FFFF;
    (format!("#{rgb:06x}"), a)
}

fn parse_float(opt: Option<&String>) -> Option<f32> {
    let s = opt?.trim();
    let num_end = s
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != '+' && c != 'e' && c != 'E')
        .unwrap_or(s.len());
    s[..num_end].parse::<f32>().ok()
}

fn map_line_cap(opt: Option<&String>) -> Option<&'static str> {
    match opt?.as_str() {
        "butt" | "0" => Some("butt"),
        "round" | "1" => Some("round"),
        "square" | "2" => Some("square"),
        _ => None,
    }
}

fn map_line_join(opt: Option<&String>) -> Option<&'static str> {
    match opt?.as_str() {
        "miter" | "0" => Some("miter"),
        "round" | "1" => Some("round"),
        "bevel" | "2" => Some("bevel"),
        _ => None,
    }
}
