//! Android 二进制 AndroidManifest.xml (AXML / ResXMLTree) 纯 Rust 解析器
//! 兼容 UTF-8 / UTF-16LE StringPool 以及按系统 ResourceMap ID 反查被混淆的属性名。

use std::collections::HashMap;

const RES_STRING_POOL_TYPE: u16 = 0x0001;
const RES_XML_TYPE: u16 = 0x0003;
const RES_XML_START_ELEMENT_TYPE: u16 = 0x0102;
const RES_XML_END_ELEMENT_TYPE: u16 = 0x0103;
const RES_XML_RESOURCE_MAP_TYPE: u16 = 0x0180;

const UTF8_FLAG: u32 = 1 << 8;

/// AXML 解析事件
#[derive(Debug, Clone)]
pub enum AxmlEvent {
    StartElement {
        name: String,
        attrs: HashMap<String, String>,
    },
    EndElement {
        name: String,
    },
}

/// 解析二进制 AndroidManifest.xml 并返回全部元素开始/结束事件
pub fn parse_axml(data: &[u8]) -> Option<Vec<AxmlEvent>> {
    if data.len() < 8 {
        return None;
    }
    let root_type = read_u16(data, 0)?;
    let root_header_size = read_u16(data, 2)? as usize;
    let root_size = (read_u32(data, 4)? as usize).min(data.len());
    if root_type != RES_XML_TYPE || root_header_size < 8 || root_header_size > root_size {
        return None;
    }

    let mut strings: Vec<String> = Vec::new();
    let mut resource_ids: Vec<u32> = Vec::new();
    let mut events = Vec::new();

    let mut pos = root_header_size;
    while pos + 8 <= root_size {
        let chunk_type = read_u16(data, pos)?;
        let header_size = read_u16(data, pos + 2)? as usize;
        let chunk_size = read_u32(data, pos + 4)? as usize;
        if chunk_size < 8 || pos + chunk_size > root_size {
            break;
        }
        let chunk = &data[pos..pos + chunk_size];

        match chunk_type {
            RES_STRING_POOL_TYPE => {
                if let Some(pool) = parse_string_pool(chunk) {
                    strings = pool;
                }
            }
            RES_XML_RESOURCE_MAP_TYPE => {
                let mut offset = header_size;
                while offset + 4 <= chunk.len() {
                    if let Some(id) = read_u32(chunk, offset) {
                        resource_ids.push(id);
                    }
                    offset += 4;
                }
            }
            RES_XML_START_ELEMENT_TYPE => {
                if header_size + 20 <= chunk.len() {
                    let name_idx = read_u32(chunk, header_size + 4)? as usize;
                    let attr_start = read_u16(chunk, header_size + 8)? as usize;
                    let attr_size = read_u16(chunk, header_size + 10)? as usize;
                    let attr_count = read_u16(chunk, header_size + 12)? as usize;
                    let tag_name = strings.get(name_idx).cloned().unwrap_or_default();

                    let mut attrs = HashMap::new();
                    let attr_base = header_size + attr_start;
                    if attr_size >= 20 {
                        for i in 0..attr_count {
                            let off = attr_base + i * attr_size;
                            if off + 20 > chunk.len() {
                                break;
                            }
                            let attr_name_idx = read_u32(chunk, off + 4)? as usize;
                            let raw_value_idx = read_i32(chunk, off + 8)?;
                            let val_type = chunk[off + 15];
                            let val_data = read_u32(chunk, off + 16)?;

                            // 先读字符串池名称；若被混淆或缺失则回退至 Android 框架标准资源 ID 映射
                            let mut attr_name =
                                strings.get(attr_name_idx).cloned().unwrap_or_default();
                            if attr_name.is_empty() {
                                if let Some(&res_id) = resource_ids.get(attr_name_idx) {
                                    if let Some(known) = known_android_attr(res_id) {
                                        attr_name = known.to_string();
                                    }
                                }
                            } else if let Some(&res_id) = resource_ids.get(attr_name_idx) {
                                // 如果属性名被混淆成非 ASCII 或极短乱码，同时保留标准名兜底
                                if let Some(known) = known_android_attr(res_id) {
                                    attr_name = known.to_string();
                                }
                            }

                            if attr_name.is_empty() {
                                continue;
                            }

                            if let Some(val) =
                                decode_typed_value(val_type, val_data, raw_value_idx, &strings)
                            {
                                attrs.insert(attr_name, val);
                            }
                        }
                    }

                    events.push(AxmlEvent::StartElement {
                        name: tag_name,
                        attrs,
                    });
                }
            }
            RES_XML_END_ELEMENT_TYPE => {
                if header_size + 8 <= chunk.len() {
                    let name_idx = read_u32(chunk, header_size + 4)? as usize;
                    let tag_name = strings.get(name_idx).cloned().unwrap_or_default();
                    events.push(AxmlEvent::EndElement { name: tag_name });
                }
            }
            _ => {}
        }

        pos += chunk_size;
    }

    Some(events)
}

/// 解析 Android ResStringPool（AXML 与 resources.arsc 共用）
pub fn parse_string_pool(chunk: &[u8]) -> Option<Vec<String>> {
    if chunk.len() < 28 {
        return None;
    }
    let header_size = read_u16(chunk, 2)? as usize;
    let string_count = read_u32(chunk, 8)? as usize;
    let flags = read_u32(chunk, 16)?;
    let strings_start = read_u32(chunk, 20)? as usize;

    // 防止异常文件导致巨量内存分配
    if string_count > 1_000_000 || strings_start > chunk.len() {
        return None;
    }

    let is_utf8 = (flags & UTF8_FLAG) != 0;
    let mut out = Vec::with_capacity(string_count.min(4096));

    for i in 0..string_count {
        let off_pos = header_size + i * 4;
        if off_pos + 4 > chunk.len() {
            break;
        }
        let rel = read_u32(chunk, off_pos)? as usize;
        let abs = strings_start.checked_add(rel)?;
        if abs >= chunk.len() {
            out.push(String::new());
            continue;
        }
        let s = if is_utf8 {
            read_pool_utf8(&chunk[abs..]).unwrap_or_default()
        } else {
            read_pool_utf16(&chunk[abs..]).unwrap_or_default()
        };
        out.push(s);
    }

    Some(out)
}

fn read_pool_utf8(slice: &[u8]) -> Option<String> {
    let mut p = 0usize;
    // 第一个长度：UTF-16 字符数（忽略，仅推进游标）
    let b0 = *slice.get(p)? as usize;
    p += 1;
    if (b0 & 0x80) != 0 {
        p += 1;
    }
    // 第二个长度：UTF-8 字节数
    let b1 = *slice.get(p)? as usize;
    p += 1;
    let byte_len = if (b1 & 0x80) != 0 {
        let b2 = *slice.get(p)? as usize;
        p += 1;
        ((b1 & 0x7F) << 8) | b2
    } else {
        b1
    };
    let end = p.checked_add(byte_len)?.min(slice.len());
    Some(String::from_utf8_lossy(&slice[p..end]).into_owned())
}

fn read_pool_utf16(slice: &[u8]) -> Option<String> {
    let mut p = 0usize;
    let w0 = read_u16(slice, p)? as usize;
    p += 2;
    let char_len = if (w0 & 0x8000) != 0 {
        let w1 = read_u16(slice, p)? as usize;
        p += 2;
        ((w0 & 0x7FFF) << 16) | w1
    } else {
        w0
    };
    let byte_len = char_len.checked_mul(2)?;
    let end = p.checked_add(byte_len)?.min(slice.len());
    let mut units = Vec::with_capacity(char_len);
    let mut cur = p;
    while cur + 2 <= end {
        units.push(u16::from_le_bytes([slice[cur], slice[cur + 1]]));
        cur += 2;
    }
    Some(String::from_utf16_lossy(&units))
}

fn decode_typed_value(
    val_type: u8,
    val_data: u32,
    raw_value_idx: i32,
    strings: &[String],
) -> Option<String> {
    match val_type {
        // TYPE_REFERENCE / TYPE_DYNAMIC_REFERENCE
        0x01 | 0x07 => Some(format!("@0x{val_data:08x}")),
        // TYPE_ATTRIBUTE
        0x02 => Some(format!("?0x{val_data:08x}")),
        // TYPE_STRING
        0x03 => strings.get(val_data as usize).cloned(),
        // TYPE_FLOAT
        0x04 => Some(format!("{}", f32::from_bits(val_data))),
        // TYPE_DIMENSION（Android 复数编码，提取浮点数值供 vector width/height/strokeWidth 使用）
        0x05 => Some(format!("{:.2}", decode_android_complex(val_data))),
        // TYPE_INT_DEC
        0x10 => Some(format!("{}", val_data as i32)),
        // TYPE_INT_HEX
        0x11 => Some(format!("0x{val_data:x}")),
        // TYPE_INT_BOOLEAN
        0x12 => Some(if val_data != 0 { "true" } else { "false" }.to_string()),
        // Color types
        0x1c..=0x1f => Some(format!("#{val_data:08x}")),
        _ => {
            if raw_value_idx >= 0 {
                strings.get(raw_value_idx as usize).cloned()
            } else {
                Some(format!("{val_data}"))
            }
        }
    }
}

/// Android 框架公共属性 Resource ID 映射表（抵抗资源名混淆）
fn known_android_attr(res_id: u32) -> Option<&'static str> {
    match res_id {
        0x01010001 => Some("label"),
        0x01010002 => Some("icon"),
        0x01010003 => Some("name"),
        0x0101000f => Some("debuggable"),
        0x01010010 => Some("exported"),
        0x0101020c => Some("minSdkVersion"),
        0x0101021b => Some("versionCode"),
        0x0101021c => Some("versionName"),
        0x01010270 => Some("targetSdkVersion"),
        0x01010271 => Some("maxSdkVersion"),
        0x01010280 => Some("allowBackup"),
        0x01010281 => Some("glEsVersion"),
        0x0101028e => Some("required"),
        0x010104ea => Some("extractNativeLibs"),
        0x010104ec => Some("usesCleartextTraffic"),
        0x0101052c => Some("roundIcon"),
        0x01010572 => Some("compileSdkVersion"),
        0x01010573 => Some("compileSdkVersionCodename"),
        0x01010014 => Some("drawable"),
        // VectorDrawable / Shape / Gradient 常用框架属性 ID
        0x01010155 => Some("height"),
        0x01010159 => Some("width"),
        0x0101019d => Some("startColor"),
        0x0101019e => Some("endColor"),
        0x0101019f => Some("angle"),
        0x010101a0 => Some("type"),
        0x010101a5 => Some("color"),
        0x010101b5 => Some("pivotX"),
        0x010101b6 => Some("pivotY"),
        0x0101020b => Some("centerColor"),
        0x01010324 => Some("scaleX"),
        0x01010325 => Some("scaleY"),
        0x01010326 => Some("rotation"),
        0x01010402 => Some("viewportWidth"),
        0x01010403 => Some("viewportHeight"),
        0x01010404 => Some("fillColor"),
        0x01010405 => Some("pathData"),
        0x01010406 => Some("strokeColor"),
        0x01010407 => Some("strokeWidth"),
        0x01010408 => Some("strokeAlpha"),
        0x01010409 => Some("fillAlpha"),
        0x0101040b => Some("strokeLineCap"),
        0x0101040c => Some("strokeLineJoin"),
        0x01010457 => Some("translateX"),
        0x01010458 => Some("translateY"),
        0x01010510 => Some("offset"),
        0x0101051e => Some("fillType"),
        0x0101051f => Some("startX"),
        0x01010520 => Some("startY"),
        0x01010521 => Some("endX"),
        0x01010522 => Some("endY"),
        0x01010523 => Some("centerX"),
        0x01010524 => Some("centerY"),
        0x01010525 => Some("gradientRadius"),
        _ => None,
    }
}

/// 解码 Android TypedValue COMPLEX_MANTISSA / COMPLEX_RADIX 浮点数
pub fn decode_android_complex(data: u32) -> f32 {
    let mantissa = ((data as i32) >> 8) as f32;
    let radix = (data >> 4) & 0x03;
    let mult = match radix {
        0 => 1.0_f32,
        1 => 1.0_f32 / (1 << 7) as f32,
        2 => 1.0_f32 / (1 << 15) as f32,
        3 => 1.0_f32 / (1 << 23) as f32,
        _ => 1.0_f32,
    };
    mantissa * mult
}

#[inline]
pub fn read_u16(b: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(off..off + 2)?.try_into().ok()?))
}

#[inline]
pub fn read_u32(b: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

#[inline]
pub fn read_i32(b: &[u8], off: usize) -> Option<i32> {
    Some(i32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}
