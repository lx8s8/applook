//! 跨平台透明圆角缩略图 + 右下角胶囊角标渲染器（同时服务 Windows COM BGRA 与 Linux freedesktop PNG）

use std::io::Cursor;
use std::path::Path;

use image::{imageops::FilterType, ImageFormat, Rgba, RgbaImage};

use crate::formats::detect_kind;
use crate::model::PackageKind;

/// 按包类型枚举返回统一格式角标文案与 RGB 品牌色
pub fn badge_for_kind(kind: PackageKind) -> (&'static str, [u8; 3]) {
    match kind {
        PackageKind::Apk => ("APK", [0x16, 0xA3, 0x4A]),
        PackageKind::Aab => ("AAB", [0x0D, 0x94, 0x88]),
        PackageKind::Apkm => ("APKM", [0x15, 0x80, 0x3D]),
        PackageKind::Apks => ("APKS", [0x15, 0x80, 0x3D]),
        PackageKind::Xapk => ("XAPK", [0x15, 0x80, 0x3D]),
        PackageKind::Aar => ("AAR", [0x05, 0x96, 0x69]),
        PackageKind::Ipa => ("IPA", [0x25, 0x63, 0xEB]),
        PackageKind::Tipa => ("TIPA", [0x4F, 0x46, 0xE5]),
        PackageKind::XcArchive => ("ARC", [0x7C, 0x3A, 0xED]),
        PackageKind::AppEx => ("EXT", [0x63, 0x66, 0xF1]),
        PackageKind::MobileProvision => ("PROV", [0x02, 0x84, 0xC7]),
        PackageKind::Hap => ("HAP", [0x43, 0x38, 0xCA]),
        PackageKind::Hsp => ("HSP", [0x4F, 0x46, 0xE5]),
        PackageKind::HarmonyApp => ("HAP", [0x43, 0x38, 0xCA]),
        PackageKind::Deb => ("DEB", [0xBE, 0x12, 0x3C]),
        PackageKind::Pkg => ("PKG", [0x6D, 0x28, 0xD9]),
        PackageKind::Ps5Pkg | PackageKind::Ps5Exfat | PackageKind::Ps5Folder => {
            ("PS5", [0x1D, 0x4E, 0xD8])
        }
        PackageKind::Ps5Ffpfsc => ("PFSC", [0x1D, 0x4E, 0xD8]),
        PackageKind::Ps4Pkg => ("PS4", [0x25, 0x63, 0xEB]),
        PackageKind::Ps3Pkg | PackageKind::Ps3Folder | PackageKind::Ps3Iso => {
            ("PS3", [0x4F, 0x46, 0xE5])
        }
        PackageKind::Ps2Iso => ("PS2", [0x1E, 0x40, 0xAF]),
        PackageKind::SwitchNsp => ("NSP", [0xE1, 0x1D, 0x48]),
        PackageKind::SwitchXci => ("XCI", [0xBE, 0x12, 0x3C]),
        PackageKind::WiiuFolder => ("WIIU", [0x00, 0x9A, 0xC7]),
        PackageKind::Xbox360Pkg | PackageKind::Xbox360Iso => ("X360", [0x16, 0xA3, 0x4A]),
        PackageKind::Msix | PackageKind::MsixBundle => ("MSIX", [0x02, 0x84, 0xC7]),
        PackageKind::Appx | PackageKind::AppxBundle => ("APPX", [0x03, 0x69, 0xA1]),
        PackageKind::Nupkg => ("NUPKG", [0xD9, 0x77, 0x06]),
    }
}

/// 按扩展名与文件头前 16 字节返回格式胶囊文案与 RGB 颜色（兼容无路径的 Windows IStream 沙箱场景）
pub fn badge_for_name_and_head(file_name: &str, head: &[u8]) -> (&'static str, [u8; 3]) {
    let lower = file_name.to_ascii_lowercase();
    if lower.ends_with(".apk.1") {
        return ("APK", [0x16, 0xA3, 0x4A]);
    }
    if lower.ends_with(".hap.1") {
        return ("HAP", [0x43, 0x38, 0xCA]);
    }
    let ext = Path::new(&lower)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "apk" => ("APK", [0x16, 0xA3, 0x4A]),
        "aab" => ("AAB", [0x0D, 0x94, 0x88]),
        "apkm" => ("APKM", [0x15, 0x80, 0x3D]),
        "apks" => ("APKS", [0x15, 0x80, 0x3D]),
        "xapk" => ("XAPK", [0x15, 0x80, 0x3D]),
        "aar" => ("AAR", [0x05, 0x96, 0x69]),
        "ipa" => ("IPA", [0x25, 0x63, 0xEB]),
        "tipa" => ("TIPA", [0x4F, 0x46, 0xE5]),
        "hap" => ("HAP", [0x43, 0x38, 0xCA]),
        "hsp" => ("HSP", [0x4F, 0x46, 0xE5]),
        "deb" => ("DEB", [0xBE, 0x12, 0x3C]),
        "pkg" => {
            if !head.is_empty() {
                match crate::formats::game_ps::sniff_pkg_kind_from_head(head) {
                    PackageKind::Ps5Pkg => return ("PS5", [0x1D, 0x4E, 0xD8]),
                    PackageKind::Ps4Pkg => return ("PS4", [0x25, 0x63, 0xEB]),
                    PackageKind::Ps3Pkg => return ("PS3", [0x4F, 0x46, 0xE5]),
                    PackageKind::Ps5Exfat => return ("PS5", [0x1D, 0x4E, 0xD8]),
                    _ => {}
                }
            }
            ("PKG", [0x6D, 0x28, 0xD9])
        }
        "nsp" => ("NSP", [0xE1, 0x1D, 0x48]),
        "xci" => ("XCI", [0xBE, 0x12, 0x3C]),
        "exfat" => ("PS5", [0x1D, 0x4E, 0xD8]),
        "ffpfsc" => ("PFSC", [0x1D, 0x4E, 0xD8]),
        "xex" => ("X360", [0x16, 0xA3, 0x4A]),
        "msix" | "msixbundle" => ("MSIX", [0x02, 0x84, 0xC7]),
        "appx" | "appxbundle" => ("APPX", [0x03, 0x69, 0xA1]),
        "nupkg" | "snupkg" => ("NUPKG", [0xD9, 0x77, 0x06]),
        _ => {
            if head.len() >= 4 && crate::formats::game_xbox::is_xbox360_magic(head) {
                return ("X360", [0x16, 0xA3, 0x4A]);
            }
            ("APP", [0x47, 0x55, 0x69])
        }
    }
}

/// 跨平台统一缩略图角标样式 DTO（供 macOS Swift 等原生缩略图绘制器直接复用，消除多端颜色与文案漂移）
#[derive(Debug, Clone, serde::Serialize)]
pub struct BadgeStyleInfo {
    pub text: String,
    pub rgb: u32,
}

/// 按磁盘路径返回统一格式胶囊文案与 0xRRGGBB 品牌色
pub fn badge_style_for_path(path: &Path) -> BadgeStyleInfo {
    let (text, [r, g, b]) = badge_for_path(path);
    let rgb = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
    BadgeStyleInfo {
        text: text.to_string(),
        rgb,
    }
}

/// 按磁盘路径返回格式胶囊文案与 RGB 颜色（自动嗅探 `.pkg` / `.iso` / 解包游戏目录魔数）
pub fn badge_for_path(path: &Path) -> (&'static str, [u8; 3]) {
    if let Some(kind) = detect_kind(path) {
        return badge_for_kind(kind);
    }
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let mut head = [0u8; 16];
    let n = std::fs::File::open(path)
        .and_then(|mut f| std::io::Read::read(&mut f, &mut head))
        .unwrap_or(0);
    badge_for_name_and_head(file_name, &head[..n])
}

/// 合成透明圆角缩略图 + 右下角高清矢量格式角标，返回标准 RGBA 图像画布
pub fn compose_thumbnail_rgba(
    icon_png: Option<&[u8]>,
    badge_text: &str,
    badge_rgb: [u8; 3],
    size: u32,
) -> RgbaImage {
    let side = size.clamp(16, 512);
    let mut canvas = RgbaImage::from_pixel(side, side, Rgba([0, 0, 0, 0]));

    let margin = if side <= 24 {
        1
    } else if side <= 36 {
        2
    } else {
        ((side as f32) * 0.055).round() as u32
    };
    let icon_side = side.saturating_sub(margin * 2).max(12);
    let radius = (icon_side as f32) * 0.2237;

    let decoded = icon_png.and_then(|b| image::load_from_memory(b).ok());
    if let Some(img) = decoded {
        let resized = img
            .resize_exact(icon_side, icon_side, FilterType::Lanczos3)
            .to_rgba8();
        for y in 0..icon_side {
            for x in 0..icon_side {
                let cov = rounded_rect_coverage(
                    x as f32 + 0.5,
                    y as f32 + 0.5,
                    icon_side as f32,
                    icon_side as f32,
                    radius,
                );
                if cov <= 0.0 {
                    continue;
                }
                let mut px = *resized.get_pixel(x, y);
                px[3] = ((px[3] as f32) * cov).round().clamp(0.0, 255.0) as u8;
                blend_pixel(&mut canvas, margin + x, margin + y, px);
            }
        }
        // 尺寸 >= 44px 时叠加右下角高清矢量胶囊角标（小尺寸 16~43px 保持封面纯净清晰）
        if side >= 44 {
            draw_corner_badge(&mut canvas, margin, icon_side, badge_text, badge_rgb);
        }
    } else {
        // 无内嵌图标时绘制渐变圆角卡 + 高清矢量居中标签
        for y in 0..icon_side {
            let t = y as f32 / (icon_side.max(1) as f32);
            let r = lerp_u8(lighten(badge_rgb[0], 0.16), darken(badge_rgb[0], 0.24), t);
            let g = lerp_u8(lighten(badge_rgb[1], 0.16), darken(badge_rgb[1], 0.24), t);
            let b = lerp_u8(lighten(badge_rgb[2], 0.16), darken(badge_rgb[2], 0.24), t);
            for x in 0..icon_side {
                let cov = rounded_rect_coverage(
                    x as f32 + 0.5,
                    y as f32 + 0.5,
                    icon_side as f32,
                    icon_side as f32,
                    radius,
                );
                if cov > 0.0 {
                    let a = (cov * 255.0).round().clamp(0.0, 255.0) as u8;
                    blend_pixel(&mut canvas, margin + x, margin + y, Rgba([r, g, b, a]));
                }
            }
        }
        let max_w = (icon_side as f32) * 0.78;
        let base_h = (icon_side as f32) * 0.30;
        let mut fh = base_h;
        let mut stroke_r = (fh * 0.115).max(0.75);
        let measured_w = measure_vector_text(badge_text, fh, stroke_r);
        if measured_w > max_w && measured_w > 0.0 {
            let shrink = max_w / measured_w;
            fh *= shrink;
            stroke_r = (fh * 0.115).max(0.65);
        }
        let tw = measure_vector_text(badge_text, fh, stroke_r);
        let tx = margin as f32 + ((icon_side as f32) - tw) * 0.5;
        let ty = margin as f32 + ((icon_side as f32) - (fh + stroke_r * 2.0)) * 0.5 + stroke_r;
        draw_vector_text(&mut canvas, tx, ty, badge_text, fh, stroke_r, Rgba([255, 255, 255, 255]));
    }

    canvas
}

/// 合成透明圆角缩略图 + 右下角格式角标，返回 `size * size * 4` 预乘 BGRA 像素缓冲（供 Windows HBITMAP）
pub fn compose_thumbnail_bgra(
    icon_png: Option<&[u8]>,
    badge_text: &str,
    badge_rgb: [u8; 3],
    size: u32,
) -> Vec<u8> {
    let canvas = compose_thumbnail_rgba(icon_png, badge_text, badge_rgb, size);
    let mut bgra = Vec::with_capacity((canvas.width() * canvas.height() * 4) as usize);
    for px in canvas.pixels() {
        let a = px[3] as u32;
        let pr = ((px[0] as u32 * a + 127) / 255) as u8;
        let pg = ((px[1] as u32 * a + 127) / 255) as u8;
        let pb = ((px[2] as u32 * a + 127) / 255) as u8;
        bgra.extend_from_slice(&[pb, pg, pr, px[3]]);
    }
    bgra
}

/// 合成透明圆角缩略图 + 右下角格式角标，编码为标准 PNG 字节（供 Linux freedesktop Thumbnailer）
pub fn compose_thumbnail_png(
    icon_png: Option<&[u8]>,
    badge_text: &str,
    badge_rgb: [u8; 3],
    size: u32,
) -> Result<Vec<u8>, String> {
    let canvas = compose_thumbnail_rgba(icon_png, badge_text, badge_rgb, size);
    let mut out = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(canvas)
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|e| format!("PNG 编码失败: {e}"))?;
    Ok(out.into_inner())
}

/// 在圆角主图右下角叠加带柔和阴影、双层抗锯齿白边与 SDF 矢量字体的高清胶囊角标
fn draw_corner_badge(
    canvas: &mut RgbaImage,
    margin: u32,
    icon_side: u32,
    text: &str,
    rgb: [u8; 3],
) {
    let side_f = icon_side as f32;
    let char_cnt = text.chars().count().max(1);
    // 按字符数微调字号，保证 3 字（XCI/PS5/APK）大气清晰，4~5 字（X360/WIIU/NUPKG）比例协调不越界
    let h_ratio = match char_cnt {
        1..=3 => 0.122,
        4 => 0.108,
        _ => 0.095,
    };
    let mut fh = (side_f * h_ratio).clamp(7.0, 62.0);
    let mut stroke_r = (fh * 0.115).max(0.70);
    let max_badge_w = side_f * 0.62;
    let init_pad_x = (fh * 0.42).max(3.2);

    let mut tw = measure_vector_text(text, fh, stroke_r);
    if tw + init_pad_x * 2.0 > max_badge_w && tw > 0.0 {
        let shrink = (max_badge_w - init_pad_x * 2.0).max(8.0) / tw;
        fh *= shrink;
        stroke_r = (fh * 0.115).max(0.66);
        tw = measure_vector_text(text, fh, stroke_r);
    }

    let pad_x = (fh * 0.42).max(3.2);
    let pad_y = (fh * 0.26).max(2.0);
    let bw = (tw + pad_x * 2.0).min(side_f - 4.0);
    let bh = fh + stroke_r * 2.0 + pad_y * 2.0;
    let inset = (side_f * 0.032).max(2.0);

    let bx = margin as f32 + (side_f - bw - inset).max(0.0);
    let by = margin as f32 + (side_f - bh - inset).max(0.0);
    let br = bh * 0.48;
    let border_w = (bh * 0.075).clamp(1.25, 4.5);
    let shadow_blur = (bh * 0.10).clamp(1.5, 6.0);
    let shadow_dy = (bh * 0.045).clamp(0.8, 3.0);

    let min_x = (bx - shadow_blur - 1.0).floor().max(0.0) as u32;
    let max_x = ((bx + bw + shadow_blur + 1.0).ceil() as u32).min(canvas.width());
    let min_y = (by - shadow_blur - 1.0).floor().max(0.0) as u32;
    let max_y = ((by + bh + shadow_blur + shadow_dy + 1.0).ceil() as u32).min(canvas.height());

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;

            // 先计算胶囊本体有符号距离，内部完全不透明区域短路跳过外阴影与混合以提升高分渲染速度
            let outer_sdf = rounded_rect_sdf(px - bx, py - by, bw, bh, br);
            if outer_sdf <= -border_w - 0.5 {
                canvas.put_pixel(x, y, Rgba([rgb[0], rgb[1], rgb[2], 255]));
                continue;
            }

            // 1. 柔和外投影（提升浅色背景下的边界层次感）
            let s_sdf = rounded_rect_sdf(px - bx, py - (by + shadow_dy), bw, bh, br);
            if s_sdf < shadow_blur {
                let s_cov = ((shadow_blur - s_sdf) / (shadow_blur * 1.45)).clamp(0.0, 1.0);
                let s_alpha = (s_cov * s_cov * 96.0).round().clamp(0.0, 255.0) as u8;
                if s_alpha > 0 {
                    blend_pixel(canvas, x, y, Rgba([0, 0, 0, s_alpha]));
                }
            }

            // 2. 双层 SDF 抗锯齿：外白描边 + 内主题色填充（内外边缘均无锯齿）
            let outer_cov = (0.5 - outer_sdf).clamp(0.0, 1.0);
            if outer_cov <= 0.0 {
                continue;
            }
            let inner_cov = (0.5 - (outer_sdf + border_w)).clamp(0.0, 1.0);

            // 在白边与内填充之间做平滑线性混合
            let t = inner_cov;
            let r = (255.0 * (1.0 - t) + rgb[0] as f32 * t).round().clamp(0.0, 255.0) as u8;
            let g = (255.0 * (1.0 - t) + rgb[1] as f32 * t).round().clamp(0.0, 255.0) as u8;
            let b = (255.0 * (1.0 - t) + rgb[2] as f32 * t).round().clamp(0.0, 255.0) as u8;
            let edge_a = 244.0 * (1.0 - t) + 255.0 * t;
            let a = (outer_cov * edge_a).round().clamp(0.0, 255.0) as u8;
            blend_pixel(canvas, x, y, Rgba([r, g, b, a]));
        }
    }

    // 3. 高清解析 SDF 矢量粗圆体字符
    let tx = bx + (bw - tw) * 0.5;
    let ty = by + (bh - (fh + stroke_r * 2.0)) * 0.5 + stroke_r;
    draw_vector_text(canvas, tx, ty, text, fh, stroke_r, Rgba([255, 255, 255, 255]));
}

/// 抗锯齿圆角矩形覆盖率（基于有符号距离场 SDF）
fn rounded_rect_coverage(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let sdf = rounded_rect_sdf(x, y, w, h, r);
    (0.5 - sdf).clamp(0.0, 1.0)
}

/// 计算点到圆角矩形的有符号距离
fn rounded_rect_sdf(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let cx = w * 0.5;
    let cy = h * 0.5;
    let qx = (x - cx).abs() - (cx - r);
    let qy = (y - cy).abs() - (cy - r);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

/// 标准 Alpha 合成（Source-Over）混合单个像素
fn blend_pixel(canvas: &mut RgbaImage, x: u32, y: u32, src: Rgba<u8>) {
    if x >= canvas.width() || y >= canvas.height() || src[3] == 0 {
        return;
    }
    let dst = canvas.get_pixel_mut(x, y);
    let sa = src[3] as f32 / 255.0;
    if sa >= 1.0 {
        *dst = src;
        return;
    }
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return;
    }
    for c in 0..3 {
        let v = (src[c] as f32 * sa + dst[c] as f32 * da * (1.0 - sa)) / out_a;
        dst[c] = v.round().clamp(0.0, 255.0) as u8;
    }
    dst[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

/// 通道提亮辅助函数
fn lighten(v: u8, frac: f32) -> u8 {
    (v as f32 + (255.0 - v as f32) * frac).round().clamp(0.0, 255.0) as u8
}

/// 通道压暗辅助函数
fn darken(v: u8, frac: f32) -> u8 {
    (v as f32 * (1.0 - frac)).round().clamp(0.0, 255.0) as u8
}

/// 通道线性插值辅助函数
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8
}

// ==================== 零外部字体依赖的高清解析 SDF 矢量字形引擎 ====================

#[derive(Clone, Copy)]
enum StrokePrim {
    /// 线段：(x1, y1) -> (x2, y2)，归一化高度 y ∈ [0, 1]
    Line(f32, f32, f32, f32),
    /// 圆弧：圆心 (cx, cy)、半径 r、起止角度（度，屏幕坐标系 +x=0°,+y=90°, 顺时针 a0 < a1）
    Arc(f32, f32, f32, f32, f32),
}

/// 返回字符的归一化几何宽度与解析矢量笔画（零位图锯齿，任意尺寸 Retina 锐利）
fn vector_glyph(ch: char) -> (f32, &'static [StrokePrim]) {
    use StrokePrim::{Arc, Line};
    const G0: &[StrokePrim] = &[
        Line(0.0, 0.30, 0.0, 0.70),
        Line(0.60, 0.30, 0.60, 0.70),
        Arc(0.30, 0.30, 0.30, 180.0, 360.0),
        Arc(0.30, 0.70, 0.30, 0.0, 180.0),
    ];
    const G1: &[StrokePrim] = &[
        Line(0.05, 0.18, 0.25, 0.0),
        Line(0.25, 0.0, 0.25, 1.0),
        Line(0.04, 1.0, 0.46, 1.0),
    ];
    const G2: &[StrokePrim] = &[
        Arc(0.29, 0.26, 0.26, 195.0, 395.0),
        Line(0.503, 0.409, 0.02, 1.0),
        Line(0.02, 1.0, 0.56, 1.0),
    ];
    const G3: &[StrokePrim] = &[
        Arc(0.28, 0.24, 0.24, -155.0, 90.0),
        Arc(0.28, 0.74, 0.26, -90.0, 155.0),
    ];
    const G4: &[StrokePrim] = &[
        Line(0.45, 1.0, 0.45, 0.0),
        Line(0.45, 0.0, 0.02, 0.68),
        Line(0.02, 0.68, 0.60, 0.68),
    ];
    const G5: &[StrokePrim] = &[
        Line(0.53, 0.0, 0.06, 0.0),
        Line(0.06, 0.0, 0.06, 0.45),
        Line(0.06, 0.45, 0.30, 0.45),
        Arc(0.30, 0.725, 0.275, -90.0, 155.0),
    ];
    const G6: &[StrokePrim] = &[
        Arc(0.29, 0.28, 0.28, 180.0, 335.0),
        Line(0.01, 0.28, 0.01, 0.72),
        Arc(0.29, 0.72, 0.28, -90.0, 270.0),
    ];
    const G7: &[StrokePrim] = &[Line(0.02, 0.0, 0.56, 0.0), Line(0.56, 0.0, 0.18, 1.0)];
    const G8: &[StrokePrim] = &[
        Arc(0.29, 0.24, 0.24, 0.0, 360.0),
        Arc(0.29, 0.74, 0.26, 0.0, 360.0),
    ];
    const G9: &[StrokePrim] = &[
        Arc(0.29, 0.28, 0.28, 0.0, 360.0),
        Line(0.57, 0.28, 0.57, 0.72),
        Arc(0.29, 0.72, 0.28, 0.0, 155.0),
    ];
    const GA: &[StrokePrim] = &[
        Line(0.02, 1.0, 0.32, 0.0),
        Line(0.32, 0.0, 0.62, 1.0),
        Line(0.13, 0.68, 0.51, 0.68),
    ];
    const GB: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.0, 0.0, 0.32, 0.0),
        Line(0.0, 0.48, 0.32, 0.48),
        Line(0.0, 1.0, 0.34, 1.0),
        Arc(0.32, 0.24, 0.24, -90.0, 90.0),
        Arc(0.34, 0.74, 0.26, -90.0, 90.0),
    ];
    const GC: &[StrokePrim] = &[
        Line(0.0, 0.30, 0.0, 0.70),
        Arc(0.30, 0.30, 0.30, 180.0, 330.0),
        Arc(0.30, 0.70, 0.30, 30.0, 180.0),
    ];
    const GD: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.0, 0.0, 0.22, 0.0),
        Line(0.0, 1.0, 0.22, 1.0),
        Line(0.60, 0.38, 0.60, 0.62),
        Arc(0.22, 0.38, 0.38, -90.0, 0.0),
        Arc(0.22, 0.62, 0.38, 0.0, 90.0),
    ];
    const GE: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.0, 0.0, 0.54, 0.0),
        Line(0.0, 0.49, 0.46, 0.49),
        Line(0.0, 1.0, 0.54, 1.0),
    ];
    const GF: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.0, 0.0, 0.54, 0.0),
        Line(0.0, 0.49, 0.46, 0.49),
    ];
    const GG: &[StrokePrim] = &[
        Line(0.0, 0.30, 0.0, 0.70),
        Arc(0.30, 0.30, 0.30, 180.0, 335.0),
        Arc(0.30, 0.70, 0.30, 0.0, 180.0),
        Line(0.60, 0.70, 0.60, 0.52),
        Line(0.33, 0.52, 0.60, 0.52),
    ];
    const GH: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.58, 0.0, 0.58, 1.0),
        Line(0.0, 0.49, 0.58, 0.49),
    ];
    const GI: &[StrokePrim] = &[Line(0.09, 0.0, 0.09, 1.0)];
    const GJ: &[StrokePrim] = &[
        Line(0.48, 0.0, 0.48, 0.72),
        Arc(0.24, 0.72, 0.24, 0.0, 165.0),
    ];
    const GK: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.56, 0.0, 0.04, 0.54),
        Line(0.20, 0.42, 0.58, 1.0),
    ];
    const GL: &[StrokePrim] = &[Line(0.0, 0.0, 0.0, 1.0), Line(0.0, 1.0, 0.50, 1.0)];
    const GM: &[StrokePrim] = &[
        Line(0.0, 1.0, 0.0, 0.0),
        Line(0.0, 0.0, 0.38, 0.64),
        Line(0.38, 0.64, 0.76, 0.0),
        Line(0.76, 0.0, 0.76, 1.0),
    ];
    const GN: &[StrokePrim] = &[
        Line(0.0, 1.0, 0.0, 0.0),
        Line(0.0, 0.0, 0.58, 1.0),
        Line(0.58, 1.0, 0.58, 0.0),
    ];
    const GP: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.0, 0.0, 0.30, 0.0),
        Line(0.0, 0.54, 0.30, 0.54),
        Arc(0.30, 0.27, 0.27, -90.0, 90.0),
    ];
    const GQ: &[StrokePrim] = &[
        Line(0.0, 0.30, 0.0, 0.70),
        Line(0.60, 0.30, 0.60, 0.70),
        Arc(0.30, 0.30, 0.30, 180.0, 360.0),
        Arc(0.30, 0.70, 0.30, 0.0, 180.0),
        Line(0.40, 0.76, 0.62, 1.02),
    ];
    const GR: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 1.0),
        Line(0.0, 0.0, 0.30, 0.0),
        Line(0.0, 0.54, 0.30, 0.54),
        Arc(0.30, 0.27, 0.27, -90.0, 90.0),
        Line(0.32, 0.54, 0.57, 1.0),
    ];
    const GS: &[StrokePrim] = &[
        Arc(0.29, 0.25, 0.25, 90.0, 340.0),
        Arc(0.29, 0.75, 0.25, -90.0, 160.0),
    ];
    const GT: &[StrokePrim] = &[Line(0.0, 0.0, 0.58, 0.0), Line(0.29, 0.0, 0.29, 1.0)];
    const GU: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.0, 0.71),
        Line(0.58, 0.0, 0.58, 0.71),
        Arc(0.29, 0.71, 0.29, 0.0, 180.0),
    ];
    const GV: &[StrokePrim] = &[Line(0.0, 0.0, 0.30, 1.0), Line(0.60, 0.0, 0.30, 1.0)];
    const GW: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.19, 1.0),
        Line(0.19, 1.0, 0.40, 0.34),
        Line(0.40, 0.34, 0.61, 1.0),
        Line(0.61, 1.0, 0.80, 0.0),
    ];
    const GX: &[StrokePrim] = &[Line(0.02, 0.0, 0.58, 1.0), Line(0.58, 0.0, 0.02, 1.0)];
    const GY: &[StrokePrim] = &[
        Line(0.0, 0.0, 0.29, 0.50),
        Line(0.58, 0.0, 0.29, 0.50),
        Line(0.29, 0.50, 0.29, 1.0),
    ];
    const GZ: &[StrokePrim] = &[
        Line(0.02, 0.0, 0.56, 0.0),
        Line(0.56, 0.0, 0.02, 1.0),
        Line(0.02, 1.0, 0.56, 1.0),
    ];

    match ch.to_ascii_uppercase() {
        '0' => (0.60, G0),
        '1' => (0.48, G1),
        '2' => (0.58, G2),
        '3' => (0.56, G3),
        '4' => (0.60, G4),
        '5' => (0.58, G5),
        '6' => (0.58, G6),
        '7' => (0.56, G7),
        '8' => (0.58, G8),
        '9' => (0.58, G9),
        'A' => (0.64, GA),
        'B' => (0.60, GB),
        'C' => (0.58, GC),
        'D' => (0.60, GD),
        'E' => (0.54, GE),
        'F' => (0.54, GF),
        'G' => (0.60, GG),
        'H' => (0.58, GH),
        'I' => (0.18, GI),
        'J' => (0.48, GJ),
        'K' => (0.58, GK),
        'L' => (0.50, GL),
        'M' => (0.76, GM),
        'N' => (0.58, GN),
        'O' => (0.60, G0),
        'P' => (0.57, GP),
        'Q' => (0.62, GQ),
        'R' => (0.58, GR),
        'S' => (0.56, GS),
        'T' => (0.58, GT),
        'U' => (0.58, GU),
        'V' => (0.60, GV),
        'W' => (0.80, GW),
        'X' => (0.60, GX),
        'Y' => (0.58, GY),
        'Z' => (0.58, GZ),
        _ => (0.35, &[]),
    }
}

/// 测量解析矢量字符串的总像素宽度（含两端描边半径与比例字距）
fn measure_vector_text(text: &str, fh: f32, stroke_r: f32) -> f32 {
    let mut total = 0.0f32;
    let gap = fh * 0.20 + stroke_r * 1.45;
    let mut first = true;
    for ch in text.chars() {
        let (gw, _) = vector_glyph(ch);
        if !first {
            total += gap;
        }
        total += gw * fh;
        first = false;
    }
    if first {
        0.0
    } else {
        total + stroke_r * 2.0
    }
}

/// 计算点到线段的精确欧氏距离
#[inline]
fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = bax * bax + bay * bay;
    let h = if denom > 1e-6 {
        ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = pax - bax * h;
    let dy = pay - bay * h;
    (dx * dx + dy * dy).sqrt()
}

/// 计算点到圆弧的精确欧氏距离（a0 < a1，单位：度）
#[inline]
fn sd_arc(px: f32, py: f32, cx: f32, cy: f32, r: f32, a0_deg: f32, a1_deg: f32) -> f32 {
    let dx = px - cx;
    let dy = py - cy;
    let sweep = a1_deg - a0_deg;
    if sweep >= 359.5 {
        return ((dx * dx + dy * dy).sqrt() - r).abs();
    }
    let mid = 0.5 * (a0_deg + a1_deg) * std::f32::consts::PI / 180.0;
    let half = 0.5 * sweep * std::f32::consts::PI / 180.0;
    let (sm, cm) = mid.sin_cos();
    let rx = dx * cm + dy * sm;
    let ry = (-dx * sm + dy * cm).abs();
    let (ey, ex) = half.sin_cos();
    if ry * ex < rx * ey {
        ((rx * rx + ry * ry).sqrt() - r).abs()
    } else {
        let ex_r = rx - r * ex;
        let ey_r = ry - r * ey;
        (ex_r * ex_r + ey_r * ey_r).sqrt()
    }
}

/// 使用解析有符号距离场绘制抗锯齿粗圆体矢量字符串
fn draw_vector_text(
    canvas: &mut RgbaImage,
    x: f32,
    y: f32,
    text: &str,
    fh: f32,
    stroke_r: f32,
    color: Rgba<u8>,
) {
    let gap = fh * 0.20 + stroke_r * 1.45;
    let mut cursor_x = x + stroke_r;
    let pad = stroke_r + 1.5;

    for ch in text.chars() {
        let (gw, prims) = vector_glyph(ch);
        let cw = gw * fh;
        if !prims.is_empty() {
            let x0 = (cursor_x - pad).floor().max(0.0) as u32;
            let x1 = ((cursor_x + cw + pad).ceil() as u32).min(canvas.width());
            let y0 = (y - pad).floor().max(0.0) as u32;
            let y1 = ((y + fh + pad).ceil() as u32).min(canvas.height());

            for py_u in y0..y1 {
                let py = py_u as f32 + 0.5;
                for px_u in x0..x1 {
                    let px = px_u as f32 + 0.5;
                    let mut min_d = f32::MAX;
                    for &prim in prims {
                        let d = match prim {
                            StrokePrim::Line(ax, ay, bx, by) => sd_segment(
                                px,
                                py,
                                cursor_x + ax * fh,
                                y + ay * fh,
                                cursor_x + bx * fh,
                                y + by * fh,
                            ),
                            StrokePrim::Arc(acx, acy, ar, a0, a1) => {
                                sd_arc(px, py, cursor_x + acx * fh, y + acy * fh, ar * fh, a0, a1)
                            }
                        };
                        if d < min_d {
                            min_d = d;
                        }
                    }
                    let cov = (stroke_r + 0.5 - min_d).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        let a = ((color[3] as f32) * cov).round().clamp(0.0, 255.0) as u8;
                        blend_pixel(canvas, px_u, py_u, Rgba([color[0], color[1], color[2], a]));
                    }
                }
            }
        }
        cursor_x += cw + gap;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compose_png_and_bgra_outputs() {
        let bgra = compose_thumbnail_bgra(None, "PS5", [0x1D, 0x4E, 0xD8], 128);
        assert_eq!(bgra.len(), 128 * 128 * 4);
        assert_eq!(bgra[3], 0);

        let png = compose_thumbnail_png(None, "WIIU", [0x00, 0x9A, 0xC7], 128).unwrap();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        let decoded = image::load_from_memory(&png).unwrap();
        assert_eq!(decoded.width(), 128);
        assert_eq!(decoded.height(), 128);
    }

    #[test]
    fn test_vector_badge_across_small_and_large_sizes() {
        // 构造纯色源图标并验证 16px 到 512px 全尺寸矢量角标渲染与透明圆角输出
        let sample = RgbaImage::from_pixel(64, 64, Rgba([30, 80, 180, 255]));
        let mut src_png = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(sample)
            .write_to(&mut src_png, ImageFormat::Png)
            .unwrap();
        let bytes = src_png.into_inner();

        for &sz in &[16u32, 32, 48, 256, 512] {
            let out = compose_thumbnail_rgba(Some(&bytes), "XCI", [0xBE, 0x12, 0x3C], sz);
            assert_eq!(out.width(), sz);
            assert_eq!(out.height(), sz);
            // 四角保持透明且中心区域为不透明像素
            assert_eq!(out.get_pixel(0, 0)[3], 0);
            assert_eq!(out.get_pixel(sz / 2, sz / 2)[3], 255);
        }

        // 校验长角标（4~5 字符）在无图兜底与有图叠加模式下均可安全渲染
        for label in &["PS5", "NSP", "WIIU", "X360", "NUPKG", "APK"] {
            let out = compose_thumbnail_rgba(Some(&bytes), label, [0x25, 0x63, 0xEB], 256);
            assert_eq!(out.width(), 256);
        }
    }
}
