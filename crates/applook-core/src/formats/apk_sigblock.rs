//! APK Signing Block (v2 / v3 / v3.1) 解析：提取签名方案与签名者 X.509 证书（DER）
//!
//! 布局（AOSP `apksigning` 规范）：
//! `[ZIP 条目] [APK Signing Block] [Central Directory] [EOCD]`
//! Block = `size(u64) | (len(u64) id(u32) value)* | size(u64) | "APK Sig Block 42"`

use std::io::{Read, Seek, SeekFrom};

pub const ID_V2: u32 = 0x7109_871a;
pub const ID_V3: u32 = 0xf053_68c0;
pub const ID_V31: u32 = 0x1b93_ad61;

const MAGIC: &[u8; 16] = b"APK Sig Block 42";
const MAX_BLOCK: u64 = 32 << 20;

/// 解析结果：命中的签名方案与按方案归属的证书 DER
#[derive(Debug, Default)]
pub struct SigBlockInfo {
    pub schemes: Vec<&'static str>,
    pub certs: Vec<(&'static str, Vec<u8>)>,
}

/// 通过 EOCD → Central Directory 偏移，精确读取紧邻其前的 APK Signing Block 原始字节
pub fn read_signing_block<R: Read + Seek>(r: &mut R) -> Option<Vec<u8>> {
    let len = r.seek(SeekFrom::End(0)).ok()?;
    if len < 22 {
        return None;
    }
    let scan = len.min(65_535 + 22) as usize;
    r.seek(SeekFrom::Start(len - scan as u64)).ok()?;
    let mut tail = vec![0u8; scan];
    r.read_exact(&mut tail).ok()?;

    let eocd = (0..=scan - 22)
        .rev()
        .find(|&i| tail[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])?;
    let cd_off = u32::from_le_bytes(tail[eocd + 16..eocd + 20].try_into().ok()?) as u64;
    if cd_off < 32 {
        return None;
    }

    r.seek(SeekFrom::Start(cd_off - 24)).ok()?;
    let mut footer = [0u8; 24];
    r.read_exact(&mut footer).ok()?;
    if &footer[8..24] != MAGIC {
        return None;
    }
    let size = u64::from_le_bytes(footer[0..8].try_into().ok()?);
    if !(24..=MAX_BLOCK).contains(&size) || size + 8 > cd_off {
        return None;
    }
    let start = cd_off - size - 8;
    r.seek(SeekFrom::Start(start)).ok()?;
    let mut block = vec![0u8; (size + 8) as usize];
    r.read_exact(&mut block).ok()?;
    Some(block)
}

/// 解析 Signing Block 的 ID-Value 对，抽取 v2 / v3 / v3.1 证书
pub fn parse_signing_block(block: &[u8]) -> SigBlockInfo {
    let mut out = SigBlockInfo::default();
    if block.len() < 32 {
        return out;
    }
    let end = block.len() - 24;
    let mut pos = 8usize;
    while pos + 12 <= end {
        let Some(pair_len) = read_u64(block, pos).map(|v| v as usize) else {
            break;
        };
        if pair_len < 4 || pos + 8 + pair_len > end {
            break;
        }
        let id = u32::from_le_bytes(block[pos + 8..pos + 12].try_into().unwrap());
        let value = &block[pos + 12..pos + 8 + pair_len];
        let scheme = match id {
            ID_V2 => Some("v2"),
            ID_V3 => Some("v3"),
            ID_V31 => Some("v3.1"),
            _ => None,
        };
        if let Some(name) = scheme {
            out.schemes.push(name);
            for der in parse_signers(value) {
                out.certs.push((name, der));
            }
        }
        pos += 8 + pair_len;
    }
    out
}

/// v2 / v3 / v3.1 的 value 均为：lp(signers)；signer = lp(signed_data) ...；
/// signed_data = lp(digests) lp(certificates) ...；certificates = (lp(cert))*
fn parse_signers(value: &[u8]) -> Vec<Vec<u8>> {
    let mut certs = Vec::new();
    let mut p = 0usize;
    let Some(signers) = read_lp(value, &mut p) else {
        return certs;
    };
    let mut sp = 0usize;
    while sp < signers.len() {
        let Some(signer) = read_lp(signers, &mut sp) else {
            break;
        };
        let mut q = 0usize;
        let Some(signed_data) = read_lp(signer, &mut q) else {
            continue;
        };
        let mut dp = 0usize;
        if read_lp(signed_data, &mut dp).is_none() {
            continue;
        }
        let Some(cert_seq) = read_lp(signed_data, &mut dp) else {
            continue;
        };
        let mut cp = 0usize;
        while cp < cert_seq.len() {
            match read_lp(cert_seq, &mut cp) {
                Some(c) => certs.push(c.to_vec()),
                None => break,
            }
        }
    }
    certs
}

fn read_u64(buf: &[u8], pos: usize) -> Option<u64> {
    Some(u64::from_le_bytes(buf.get(pos..pos + 8)?.try_into().ok()?))
}

/// 读取 u32 小端长度前缀的数据段
fn read_lp<'a>(buf: &'a [u8], pos: &mut usize) -> Option<&'a [u8]> {
    let len = u32::from_le_bytes(buf.get(*pos..*pos + 4)?.try_into().ok()?) as usize;
    let start = *pos + 4;
    let data = buf.get(start..start.checked_add(len)?)?;
    *pos = start + len;
    Some(data)
}
