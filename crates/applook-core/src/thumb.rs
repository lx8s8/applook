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

/// 合成透明圆角缩略图 + 右下角格式角标，返回标准 RGBA 图像画布
pub fn compose_thumbnail_rgba(
    icon_png: Option<&[u8]>,
    badge_text: &str,
    badge_rgb: [u8; 3],
    size: u32,
) -> RgbaImage {
    let side = size.clamp(32, 512);
    let mut canvas = RgbaImage::from_pixel(side, side, Rgba([0, 0, 0, 0]));

    let margin = ((side as f32) * 0.06).round() as u32;
    let icon_side = side.saturating_sub(margin * 2).max(16);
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
        // 尺寸 >= 48px 时叠加右下角胶囊角标
        if side >= 48 {
            draw_corner_badge(&mut canvas, margin, icon_side, badge_text, badge_rgb);
        }
    } else {
        // 无内嵌图标时绘制渐变圆角卡 + 大号居中标签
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
        let scale = (icon_side / 28).clamp(1, 6);
        let (tw, th) = measure_text(badge_text, scale);
        let tx = margin + icon_side.saturating_sub(tw) / 2;
        let ty = margin + icon_side.saturating_sub(th) / 2;
        draw_text(&mut canvas, tx, ty, badge_text, scale, Rgba([255, 255, 255, 255]));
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

/// 在圆角主图右下角叠加带白边的高对比胶囊角标
fn draw_corner_badge(
    canvas: &mut RgbaImage,
    margin: u32,
    icon_side: u32,
    text: &str,
    rgb: [u8; 3],
) {
    let scale = (icon_side / 52).clamp(1, 4);
    let (tw, th) = measure_text(text, scale);
    let pad_x = scale * 3 + 2;
    let pad_y = scale * 2 + 1;
    let bw = (tw + pad_x * 2).min(icon_side.saturating_sub(4));
    let bh = th + pad_y * 2;
    let inset = (icon_side / 28).max(2);

    let bx = margin + icon_side.saturating_sub(bw + inset);
    let by = margin + icon_side.saturating_sub(bh + inset);
    let br = (bh as f32) * 0.42;
    let border_w = ((scale as f32) * 0.7).max(1.2);

    for dy in 0..bh {
        for dx in 0..bw {
            let px = dx as f32 + 0.5;
            let py = dy as f32 + 0.5;
            let outer_sdf = rounded_rect_sdf(px, py, bw as f32, bh as f32, br);
            let outer_cov = (0.5 - outer_sdf).clamp(0.0, 1.0);
            if outer_cov <= 0.0 {
                continue;
            }
            let color = if outer_sdf > -border_w {
                Rgba([255, 255, 255, (outer_cov * 238.0).round() as u8])
            } else {
                Rgba([rgb[0], rgb[1], rgb[2], (outer_cov * 255.0).round() as u8])
            };
            blend_pixel(canvas, bx + dx, by + dy, color);
        }
    }

    let tx = bx + bw.saturating_sub(tw) / 2;
    let ty = by + bh.saturating_sub(th) / 2;
    draw_text(canvas, tx, ty, text, scale, Rgba([255, 255, 255, 255]));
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

/// 零字体依赖的 5×7 点阵像素字形（用于渲染 APK / IPA / PS5 / WIIU / X360 等角标）
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        _ => [0; 7],
    }
}

/// 测量点阵文本绘制宽高
fn measure_text(text: &str, scale: u32) -> (u32, u32) {
    let count = text.chars().count() as u32;
    if count == 0 {
        return (0, 0);
    }
    let w = count * 5 * scale + (count - 1) * scale;
    let h = 7 * scale;
    (w, h)
}

/// 在 RGBA 画布指定位置绘制放大点阵字符串
fn draw_text(canvas: &mut RgbaImage, x: u32, y: u32, text: &str, scale: u32, color: Rgba<u8>) {
    let mut cx = x;
    for ch in text.chars() {
        let rows = glyph_5x7(ch);
        for (ry, &bits) in rows.iter().enumerate() {
            for rx in 0..5u32 {
                if (bits & (1 << (4 - rx))) != 0 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            blend_pixel(
                                canvas,
                                cx + rx * scale + sx,
                                y + (ry as u32) * scale + sy,
                                color,
                            );
                        }
                    }
                }
            }
        }
        cx += 6 * scale;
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
}
