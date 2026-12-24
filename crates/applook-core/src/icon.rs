use std::io::{Cursor, Read};

use flate2::read::DeflateDecoder;
use image::{imageops::FilterType, DynamicImage, ImageFormat, RgbaImage};

/// 将原始图标字节（支持标准 PNG、苹果 CgBI PNG、WebP、JPEG）归一化并按需缩放为标准 PNG 字节
pub fn normalize_icon_to_png(raw: &[u8], max_size: u32) -> Option<Vec<u8>> {
    // 优先检测并还原 iOS Xcode 专有的 CgBI 魔改 PNG
    let img = if is_cgbi_png(raw) {
        decode_cgbi_png(raw)?
    } else {
        image::load_from_memory(raw).ok()?
    };

    let resized = if max_size > 0 && (img.width() > max_size || img.height() > max_size) {
        img.resize(max_size, max_size, FilterType::Lanczos3)
    } else {
        img
    };

    let mut out = Cursor::new(Vec::new());
    resized.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// 判断是否为标准支持的栅格图片头
pub fn is_supported_raster(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || (bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
        || (bytes.len() > 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF)
}

/// 判断是否为苹果 CgBI 魔改 PNG（签名后第一个 chunk 为 "CgBI"）
pub fn is_cgbi_png(bytes: &[u8]) -> bool {
    bytes.len() > 24 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") && &bytes[12..16] == b"CgBI"
}

/// 解码 iOS CgBI PNG（raw deflate + BGRA 通道交换 + 反预乘 Alpha）为标准 DynamicImage
pub fn decode_cgbi_png(bytes: &[u8]) -> Option<DynamicImage> {
    if !is_cgbi_png(bytes) {
        return None;
    }

    let mut pos = 8usize;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bit_depth = 0u8;
    let mut color_type = 0u8;
    let mut idat_stream = Vec::new();

    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[pos..pos + 4].try_into().ok()?) as usize;
        let chunk_type = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = data_start.checked_add(len)?;
        if data_end + 4 > bytes.len() {
            break;
        }
        let data = &bytes[data_start..data_end];

        match chunk_type {
            b"IHDR" if data.len() >= 13 => {
                width = u32::from_be_bytes(data[0..4].try_into().ok()?);
                height = u32::from_be_bytes(data[4..8].try_into().ok()?);
                bit_depth = data[8];
                color_type = data[9];
            }
            b"IDAT" => {
                idat_stream.extend_from_slice(data);
            }
            b"IEND" => break,
            _ => {}
        }

        pos = data_end + 4;
    }

    // CgBI 图标通常为 8-bit RGB(2) 或 RGBA(6)
    if width == 0 || height == 0 || width > 4096 || height > 4096 || bit_depth != 8 {
        return None;
    }
    let bpp: usize = match color_type {
        2 => 3,
        6 => 4,
        _ => return None,
    };

    // 使用 raw deflate 解压（CgBI 去掉了 2 字节 zlib 头与 4 字节 adler32 尾）
    let mut decoder = DeflateDecoder::new(&idat_stream[..]);
    let stride = (width as usize).checked_mul(bpp)?;
    let expected = (height as usize).checked_mul(stride + 1)?;
    let mut raw_scanlines = Vec::with_capacity(expected.min(32 << 20));
    decoder
        .by_ref()
        .take((expected + 64) as u64)
        .read_to_end(&mut raw_scanlines)
        .ok()?;
    if raw_scanlines.len() < expected {
        return None;
    }

    // 还原 PNG 行滤波并转换为标准非预乘 RGBA
    let mut prev_row = vec![0u8; stride];
    let mut curr_row = vec![0u8; stride];
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);

    for y in 0..(height as usize) {
        let row_offset = y * (stride + 1);
        let filter = raw_scanlines[row_offset];
        let src = &raw_scanlines[row_offset + 1..row_offset + 1 + stride];

        match filter {
            0 => curr_row.copy_from_slice(src),
            1 => {
                for i in 0..stride {
                    let left = if i >= bpp { curr_row[i - bpp] } else { 0 };
                    curr_row[i] = src[i].wrapping_add(left);
                }
            }
            2 => {
                for i in 0..stride {
                    curr_row[i] = src[i].wrapping_add(prev_row[i]);
                }
            }
            3 => {
                for i in 0..stride {
                    let left = if i >= bpp { curr_row[i - bpp] as u16 } else { 0 };
                    let up = prev_row[i] as u16;
                    curr_row[i] = src[i].wrapping_add(((left + up) / 2) as u8);
                }
            }
            4 => {
                for i in 0..stride {
                    let a = if i >= bpp { curr_row[i - bpp] } else { 0 };
                    let b = prev_row[i];
                    let c = if i >= bpp { prev_row[i - bpp] } else { 0 };
                    curr_row[i] = src[i].wrapping_add(paeth_predictor(a, b, c));
                }
            }
            _ => return None,
        }

        if bpp == 4 {
            for px in curr_row.chunks_exact(4) {
                let (b, g, r, a) = (px[0], px[1], px[2], px[3]);
                if a == 0 {
                    rgba.extend_from_slice(&[0, 0, 0, 0]);
                } else if a == 255 {
                    rgba.extend_from_slice(&[r, g, b, 255]);
                } else {
                    // CgBI 存储预乘 Alpha，这里做反预乘还原真实颜色
                    let a32 = a as u32;
                    let ur = ((r as u32 * 255 + a32 / 2) / a32).min(255) as u8;
                    let ug = ((g as u32 * 255 + a32 / 2) / a32).min(255) as u8;
                    let ub = ((b as u32 * 255 + a32 / 2) / a32).min(255) as u8;
                    rgba.extend_from_slice(&[ur, ug, ub, a]);
                }
            }
        } else {
            for px in curr_row.chunks_exact(3) {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
        }

        std::mem::swap(&mut prev_row, &mut curr_row);
    }

    let img = RgbaImage::from_raw(width, height, rgba)?;
    Some(DynamicImage::ImageRgba8(img))
}

#[inline]
fn paeth_predictor(a: u8, b: u8, c: u8) -> u8 {
    let a = a as i32;
    let b = b as i32;
    let c = c as i32;
    let p = a + b - c;
    let pa = (p - a).abs();
    let pb = (p - b).abs();
    let pc = (p - c).abs();
    if pa <= pb && pa <= pc {
        a as u8
    } else if pb <= pc {
        b as u8
    } else {
        c as u8
    }
}
