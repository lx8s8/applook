//! iOS / macOS `Assets.car` (Apple BOM / CoreUI CAR) 纯 Rust 图标提取器
//! 专门作为现代 Xcode 15/16+ `.ipa`（仅把 AppIcon 打包进 `Assets.car` 而无散落 PNG）的高清图标提取方案。
//! 支持解析 BOM 块表、小端 `ISTC` (CTSI) 元数据、`MLEC` (CELM) 像素流、分块 `KCBC` (CBCK)
//! 以及无压缩 / zlib / LZFSE (`bvx2`/`bvxn`) 与 `RAWD` 内嵌 PNG。

use std::io::{Cursor, Read};

use flate2::read::ZlibDecoder;
use image::{DynamicImage, ImageFormat, RgbaImage};

use crate::icon::is_supported_raster;

/// 从 `Assets.car` 字节流中提取最佳 AppIcon（返回标准 PNG 字节）
pub fn extract_app_icon_from_car(data: &[u8], preferred_names: &[String]) -> Option<Vec<u8>> {
    if data.len() < 64 || &data[0..8] != b"BOMStore" {
        return None;
    }

    let idx_off = read_be_u32(data, 16)? as usize;
    if idx_off + 4 > data.len() {
        return None;
    }
    let num_blocks = (read_be_u32(data, idx_off)? as usize).min(65_536);

    // 扫描所有 BOM 数据块中的 CTSI (`ISTC`) 图像条目并按 AppIcon 匹配度排序
    struct Candidate {
        score: i32,
        offset: usize,
        len: usize,
        width: u32,
        height: u32,
        pix_fmt: [u8; 4],
    }

    let mut cands: Vec<Candidate> = Vec::new();
    for i in 0..num_blocks {
        let entry_off = idx_off + 4 + i * 8;
        if entry_off + 8 > data.len() {
            break;
        }
        let bo = read_be_u32(data, entry_off)? as usize;
        let bl = read_be_u32(data, entry_off + 4)? as usize;
        if bl < 188 || bo.saturating_add(bl) > data.len() {
            continue;
        }
        if &data[bo..bo + 4] != b"ISTC" {
            continue;
        }
        let width = read_le_u32(data, bo + 12)?;
        let height = read_le_u32(data, bo + 16)?;
        if width < 48 || height < 48 || width > 2048 || height > 2048 || width != height {
            continue;
        }
        let pix_raw = read_le_u32(data, bo + 24)?;
        let pix_fmt = pix_raw.to_be_bytes();
        // 仅处理 ARGB（彩色位图）或 DATA（原始 PNG/JPEG）
        if &pix_fmt != b"ARGB" && &pix_fmt != b"DATA" {
            continue;
        }

        let name_slice = &data[bo + 40..bo + 168];
        let nul = name_slice.iter().position(|&b| b == 0).unwrap_or(name_slice.len());
        let name = String::from_utf8_lossy(&name_slice[..nul]);
        let lower = name.to_ascii_lowercase();

        // 计算 AppIcon 匹配权重：优先彩色、匹配 Info.plist IconName、排除 Dark / Tintable / 掩码
        let mut score = 0i32;
        let name_hit = preferred_names.iter().any(|p| {
            let pl = p.trim_end_matches(".png").to_ascii_lowercase();
            !pl.is_empty() && lower.contains(&pl)
        });
        if name_hit {
            score += 500;
        }
        if lower.contains("appicon") {
            score += 400;
        } else if lower.contains("icon") {
            score += 150;
        }
        if lower.contains("uiappearanceany") || lower.contains("appearanceany") {
            score += 200;
        }
        if lower.contains("dark") || lower.contains("tintable") || lower.contains("monochrome") {
            score -= 300;
        }
        if &pix_fmt == b"ARGB" {
            score += 120;
        }
        // 分辨率加分（优先 1024 / 512 / 180 / 120）
        score += (width.min(1024) as i32) / 4;

        // 避免误取非图标的普通大图（需包含 icon 或命中 preferred_names）
        if score < 250 {
            continue;
        }

        cands.push(Candidate {
            score,
            offset: bo,
            len: bl,
            width,
            height,
            pix_fmt,
        });
    }

    cands.sort_by(|a, b| b.score.cmp(&a.score));

    for c in cands.into_iter().take(12) {
        let block = &data[c.offset..c.offset + c.len];
        if let Some(png) = decode_ctsi_block(block, c.width, c.height, &c.pix_fmt) {
            return Some(png);
        }
    }
    None
}

fn decode_ctsi_block(block: &[u8], width: u32, height: u32, pix_fmt: &[u8; 4]) -> Option<Vec<u8>> {
    if block.len() < 184 {
        return None;
    }
    let info_len = read_le_u32(block, 168)? as usize;
    let bmp_count = read_le_u32(block, 172)? as usize;
    if bmp_count == 0 || bmp_count > 64 {
        return None;
    }
    // CTSI bitmap 数据起始偏移：176 + (bmp_count + 1) * 4 + info_len
    let bmp_start = 176usize
        .checked_add((bmp_count + 1).checked_mul(4)?)?
        .checked_add(info_len)?;
    if bmp_start + 16 > block.len() {
        return None;
    }
    let payload = &block[bmp_start..];

    // 情况 1：DWAR (RAWD) 直接内嵌 PNG/JPEG
    if payload.starts_with(b"DWAR") && payload.len() > 16 {
        let raw_len = read_le_u32(payload, 8)? as usize;
        let body = payload.get(12..12 + raw_len).unwrap_or(&payload[12..]);
        if is_supported_raster(body) {
            return Some(body.to_vec());
        }
        return None;
    }

    // 情况 2：MLEC (CELM) 位图数据流（BGRA8888 预乘像素）
    if &pix_fmt[..] != b"ARGB" || !payload.starts_with(b"MLEC") {
        return None;
    }
    let _flags = read_le_u32(payload, 4)?;
    let compression = read_le_u32(payload, 8)?;
    let field3 = read_le_u32(payload, 12)? as usize;
    let expected_bytes = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if expected_bytes > 32 << 20 {
        return None;
    }

    let bgra = if payload.get(16..20) == Some(b"KCBC") {
        // 分块压缩（Xcode 15+ 默认把 1024×1024 AppIcon 分为 4 个 CBCK 块）
        decode_cbck_chunks(&payload[16..], field3, compression, expected_bytes)?
    } else {
        // 单块流
        let body = payload.get(16..16 + field3).unwrap_or(&payload[16..]);
        decompress_celm_stream(body, compression, expected_bytes)?
    };

    if bgra.len() < expected_bytes {
        return None;
    }

    // BGRA 预乘 -> 标准非预乘 RGBA
    let mut rgba = Vec::with_capacity(expected_bytes);
    for px in bgra[..expected_bytes].chunks_exact(4) {
        let (b, g, r, a) = (px[0], px[1], px[2], px[3]);
        if a == 0 {
            rgba.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            rgba.extend_from_slice(&[r, g, b, 255]);
        } else {
            let a32 = a as u32;
            let ur = ((r as u32 * 255 + a32 / 2) / a32).min(255) as u8;
            let ug = ((g as u32 * 255 + a32 / 2) / a32).min(255) as u8;
            let ub = ((b as u32 * 255 + a32 / 2) / a32).min(255) as u8;
            rgba.extend_from_slice(&[ur, ug, ub, a]);
        }
    }

    let img = RgbaImage::from_raw(width, height, rgba)?;
    let mut out = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(img)
        .write_to(&mut out, ImageFormat::Png)
        .ok()?;
    Some(out.into_inner())
}

fn decode_cbck_chunks(
    buf: &[u8],
    chunk_count: usize,
    compression: u32,
    expected_total: usize,
) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(expected_total);
    let mut pos = 0usize;
    for _ in 0..chunk_count.min(128) {
        if pos + 20 > buf.len() || &buf[pos..pos + 4] != b"KCBC" {
            break;
        }
        let comp_len = read_le_u32(buf, pos + 16)? as usize;
        let data_start = pos + 20;
        let data_end = data_start.checked_add(comp_len)?;
        if data_end > buf.len() {
            break;
        }
        let chunk = decompress_celm_stream(&buf[data_start..data_end], compression, expected_total)?;
        out.extend_from_slice(&chunk);
        pos = data_end;
    }
    (!out.is_empty()).then_some(out)
}

fn decompress_celm_stream(src: &[u8], compression: u32, max_out: usize) -> Option<Vec<u8>> {
    match compression {
        // 0: 未压缩原始 BGRA
        0 => Some(src.to_vec()),
        // 2: zlib
        2 => {
            let mut out = Vec::new();
            ZlibDecoder::new(Cursor::new(src))
                .take(max_out as u64)
                .read_to_end(&mut out)
                .ok()?;
            Some(out)
        }
        // 3 (LZVN) / 4 (LZFSE)：均由 lzfse_rust 解码（LZFSE 块内包含 bvx2/bvxn/bvx-）
        3 | 4 => {
            let mut out = Vec::new();
            lzfse_rust::decode_bytes(src, &mut out).ok()?;
            Some(out)
        }
        _ => None,
    }
}

#[inline]
fn read_be_u32(b: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

#[inline]
fn read_le_u32(b: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}
