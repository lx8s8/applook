//! Android resources.arsc (ResTable) 纯 Rust 资源表解析器
//! 用于按资源 ID (0xPPTTIIII) 解析多语言应用名与高密度图标路径。

use super::android_axml::{parse_string_pool, read_u16, read_u32};

const RES_STRING_POOL_TYPE: u16 = 0x0001;
const RES_TABLE_TYPE: u16 = 0x0002;
const RES_TABLE_PACKAGE_TYPE: u16 = 0x0200;
const RES_TABLE_TYPE_TYPE: u16 = 0x0201;

const FLAG_SPARSE: u8 = 0x01;
const FLAG_OFFSET16: u8 = 0x02;
const ENTRY_FLAG_COMPLEX: u16 = 0x0001;
const ENTRY_FLAG_COMPACT: u16 = 0x0008;

/// 资源表中的一条候选配置值
#[derive(Debug, Clone)]
pub struct ArscEntryValue {
    pub language: [u8; 2],
    pub density: u16,
    pub value_type: u8,
    pub value_data: u32,
    pub string: Option<String>,
}

/// 按资源 ID 从 resources.arsc 检索全部配置候选值，同时返回已扫描到的语言列表
pub fn lookup_resource_values(arsc: &[u8], target_id: u32) -> Vec<ArscEntryValue> {
    let mut results = Vec::new();
    if arsc.len() < 12 || read_u16(arsc, 0) != Some(RES_TABLE_TYPE) {
        return results;
    }
    let table_header = match read_u16(arsc, 2) {
        Some(h) if h >= 12 => h as usize,
        _ => return results,
    };
    let table_size = read_u32(arsc, 4).unwrap_or(arsc.len() as u32) as usize;
    let table_end = table_size.min(arsc.len());

    let want_pkg = (target_id >> 24) & 0xFF;
    let want_type = ((target_id >> 16) & 0xFF) as u8;
    let want_entry = (target_id & 0xFFFF) as u32;

    let mut global_strings: Vec<String> = Vec::new();
    let mut pos = table_header;

    while pos + 8 <= table_end {
        let chunk_type = match read_u16(arsc, pos) {
            Some(v) => v,
            None => break,
        };
        let header_size = read_u16(arsc, pos + 2).unwrap_or(0) as usize;
        let chunk_size = read_u32(arsc, pos + 4).unwrap_or(0) as usize;
        if chunk_size < 8 || pos + chunk_size > table_end {
            break;
        }
        let chunk = &arsc[pos..pos + chunk_size];

        match chunk_type {
            RES_STRING_POOL_TYPE if global_strings.is_empty() => {
                if let Some(pool) = parse_string_pool(chunk) {
                    global_strings = pool;
                }
            }
            RES_TABLE_PACKAGE_TYPE => {
                if chunk.len() >= header_size && header_size >= 288 {
                    let pkg_id = read_u32(chunk, 8).unwrap_or(0);
                    if pkg_id == want_pkg {
                        scan_package_for_entry(
                            chunk,
                            header_size,
                            want_type,
                            want_entry,
                            &global_strings,
                            &mut results,
                        );
                    }
                }
            }
            _ => {}
        }

        pos += chunk_size;
    }

    results
}

/// 扫描 resources.arsc 收集应用声明的语言代码（去重排序）
pub fn extract_locales(arsc: &[u8]) -> Vec<String> {
    let mut locales = std::collections::BTreeSet::new();
    if arsc.len() < 12 || read_u16(arsc, 0) != Some(RES_TABLE_TYPE) {
        return Vec::new();
    }
    let table_header = read_u16(arsc, 2).unwrap_or(12) as usize;
    let table_end = (read_u32(arsc, 4).unwrap_or(arsc.len() as u32) as usize).min(arsc.len());

    let mut pos = table_header;
    while pos + 8 <= table_end {
        let chunk_type = match read_u16(arsc, pos) {
            Some(v) => v,
            None => break,
        };
        let header_size = read_u16(arsc, pos + 2).unwrap_or(0) as usize;
        let chunk_size = read_u32(arsc, pos + 4).unwrap_or(0) as usize;
        if chunk_size < 8 || pos + chunk_size > table_end {
            break;
        }
        if chunk_type == RES_TABLE_PACKAGE_TYPE && header_size >= 288 {
            let pkg = &arsc[pos..pos + chunk_size];
            let mut sub = header_size;
            while sub + 8 <= pkg.len() {
                let st = read_u16(pkg, sub).unwrap_or(0);
                let ss = read_u32(pkg, sub + 4).unwrap_or(0) as usize;
                if ss < 8 || sub + ss > pkg.len() {
                    break;
                }
                if st == RES_TABLE_TYPE_TYPE && ss >= 40 {
                    let config_off = sub + 20;
                    if let Some(locale) = parse_config_locale(&pkg[config_off..sub + ss]) {
                        locales.insert(locale);
                    }
                }
                sub += ss;
            }
        }
        pos += chunk_size;
    }

    locales.into_iter().collect()
}

fn scan_package_for_entry(
    pkg: &[u8],
    header_size: usize,
    want_type: u8,
    want_entry: u32,
    global_strings: &[String],
    out: &mut Vec<ArscEntryValue>,
) {
    let mut sub = header_size;
    while sub + 8 <= pkg.len() {
        let st = match read_u16(pkg, sub) {
            Some(v) => v,
            None => break,
        };
        let sh = read_u16(pkg, sub + 2).unwrap_or(0) as usize;
        let ss = read_u32(pkg, sub + 4).unwrap_or(0) as usize;
        if ss < 8 || sub + ss > pkg.len() {
            break;
        }
        if st == RES_TABLE_TYPE_TYPE && sh >= 20 && ss >= sh {
            let tchunk = &pkg[sub..sub + ss];
            let type_id = tchunk[8];
            let flags = tchunk[9];
            if type_id == want_type {
                let entry_count = read_u32(tchunk, 12).unwrap_or(0);
                let entries_start = read_u32(tchunk, 16).unwrap_or(0) as usize;

                // ResTable_config 从 offset 20 开始（依据 AOSP ResourceTypes.h）：
                // +0..+4 (20..24): size
                // +4..+8 (24..28): imsi (mcc/mnc)
                // +8..+12 (28..32): locale (language[2], country[2])
                // +12 (32): orientation, +13 (33): touchscreen, +14..+16 (34..36): density
                let language = if tchunk.len() >= 30 {
                    [tchunk[28], tchunk[29]]
                } else {
                    [0, 0]
                };
                let density = if tchunk.len() >= 36 {
                    read_u16(tchunk, 34).unwrap_or(0)
                } else {
                    0
                };

                if let Some(rel_off) = find_entry_offset(tchunk, sh, flags, entry_count, want_entry)
                {
                    let abs = entries_start.saturating_add(rel_off);
                    if let Some(val) =
                        parse_res_entry(tchunk, abs, language, density, global_strings)
                    {
                        out.push(val);
                    }
                }
            }
        }
        sub += ss;
    }
}

fn find_entry_offset(
    tchunk: &[u8],
    header_size: usize,
    flags: u8,
    entry_count: u32,
    want_entry: u32,
) -> Option<usize> {
    if (flags & FLAG_SPARSE) != 0 {
        // 稀疏条目：每项为 (u16 idx, u16 offset_div_4)
        for i in 0..(entry_count as usize) {
            let off = header_size + i * 4;
            let idx = read_u16(tchunk, off)? as u32;
            if idx == want_entry {
                let offset16 = read_u16(tchunk, off + 2)?;
                if offset16 == 0xFFFF {
                    return None;
                }
                return Some((offset16 as usize) * 4);
            }
        }
        None
    } else if (flags & FLAG_OFFSET16) != 0 {
        if want_entry >= entry_count {
            return None;
        }
        let off = header_size + (want_entry as usize) * 2;
        let offset16 = read_u16(tchunk, off)?;
        if offset16 == 0xFFFF {
            return None;
        }
        Some((offset16 as usize) * 4)
    } else {
        if want_entry >= entry_count {
            return None;
        }
        let off = header_size + (want_entry as usize) * 4;
        let offset32 = read_u32(tchunk, off)?;
        if offset32 == 0xFFFF_FFFF {
            return None;
        }
        Some(offset32 as usize)
    }
}

fn parse_res_entry(
    tchunk: &[u8],
    abs: usize,
    language: [u8; 2],
    density: u16,
    global_strings: &[String],
) -> Option<ArscEntryValue> {
    if abs + 8 > tchunk.len() {
        return None;
    }
    let size_or_key = read_u16(tchunk, abs)?;
    let flags = read_u16(tchunk, abs + 2)?;

    if (flags & ENTRY_FLAG_COMPACT) != 0 {
        // Android 13+ 紧凑条目（8 字节：u16 key_idx, u16 flags(高字节为 type), u32 data）
        let value_type = (flags >> 8) as u8;
        let value_data = read_u32(tchunk, abs + 4)?;
        let string = if value_type == 0x03 {
            global_strings.get(value_data as usize).cloned()
        } else {
            None
        };
        return Some(ArscEntryValue {
            language,
            density,
            value_type,
            value_data,
            string,
        });
    }

    if (flags & ENTRY_FLAG_COMPLEX) != 0 {
        return None;
    }

    let entry_size = size_or_key as usize;
    let val_off = abs + entry_size;
    if val_off + 8 > tchunk.len() {
        return None;
    }
    let value_type = tchunk[val_off + 3];
    let value_data = read_u32(tchunk, val_off + 4)?;
    let string = if value_type == 0x03 {
        global_strings.get(value_data as usize).cloned()
    } else {
        None
    };

    Some(ArscEntryValue {
        language,
        density,
        value_type,
        value_data,
        string,
    })
}

fn parse_config_locale(cfg: &[u8]) -> Option<String> {
    if cfg.len() < 12 {
        return None;
    }
    let lang = &cfg[8..10];
    let country = &cfg[10..12];
    if lang[0] == 0 && lang[1] == 0 {
        return None;
    }
    // 仅保留标准 ASCII 两位语言码
    if !lang[0].is_ascii_lowercase() || !lang[1].is_ascii_lowercase() {
        return None;
    }
    let mut s = String::new();
    s.push(lang[0] as char);
    s.push(lang[1] as char);
    if country[0].is_ascii_uppercase() && country[1].is_ascii_uppercase() {
        s.push('-');
        s.push(country[0] as char);
        s.push(country[1] as char);
    }
    Some(s)
}
