//! Android App Bundle (.aab) 专用的 Protobuf Manifest & ResourceTable 纯 Rust 解码器
//! 零 protoc 外部依赖，直接按 Wire Format 解析 aapt.pb.XmlNode 与 aapt.pb.ResourceTable。

use std::collections::HashMap;

/// Protobuf 解析得到的 XML 元素节点
#[derive(Debug, Clone, Default)]
pub struct ProtoXmlElement {
    pub name: String,
    pub attrs: HashMap<String, String>,
    pub children: Vec<ProtoXmlElement>,
}

/// 从 resources.pb 提取的单条资源候选值
#[derive(Debug, Clone)]
pub struct ProtoResourceValue {
    pub locale: String,
    pub density: u32,
    pub text: Option<String>,
    pub file_path: Option<String>,
}

/// 解析 AAB 中 `base/manifest/AndroidManifest.xml` (aapt.pb.XmlNode)
pub fn parse_proto_xml_node(bytes: &[u8]) -> Option<ProtoXmlElement> {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // XmlNode.element = 1 (LengthDelimited)
            (1, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                return parse_proto_xml_element(sub);
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    None
}

fn parse_proto_xml_element(bytes: &[u8]) -> Option<ProtoXmlElement> {
    let mut elem = ProtoXmlElement::default();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // XmlElement.name = 2 (string)
            (2, 2) => {
                let s = read_bytes(bytes, &mut pos)?;
                elem.name = String::from_utf8_lossy(s).into_owned();
            }
            // XmlElement.attribute = 3 (repeated XmlAttribute)
            (3, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some((k, v)) = parse_proto_xml_attr(sub) {
                    if !k.is_empty() {
                        elem.attrs.insert(k, v);
                    }
                }
            }
            // XmlElement.child = 4 (repeated XmlNode)
            (4, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some(child) = parse_proto_xml_node(sub) {
                    elem.children.push(child);
                }
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    Some(elem)
}

fn parse_proto_xml_attr(bytes: &[u8]) -> Option<(String, String)> {
    let mut name = String::new();
    let mut raw_value = String::new();
    let mut compiled_value: Option<String> = None;
    let mut pos = 0usize;

    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // XmlAttribute.name = 2
            (2, 2) => {
                name = String::from_utf8_lossy(read_bytes(bytes, &mut pos)?).into_owned();
            }
            // XmlAttribute.value = 3
            (3, 2) => {
                raw_value = String::from_utf8_lossy(read_bytes(bytes, &mut pos)?).into_owned();
            }
            // XmlAttribute.compiled_item = 5 (aapt.pb.Item)
            (5, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                compiled_value = parse_proto_item_as_string(sub);
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }

    let val = if !raw_value.is_empty() {
        raw_value
    } else {
        compiled_value.unwrap_or_default()
    };
    Some((name, val))
}

fn parse_proto_item_as_string(bytes: &[u8]) -> Option<String> {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // Item.ref = 1 (Reference { id = 2, name = 3 })
            (1, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some((id, rname)) = parse_proto_reference(sub) {
                    if id != 0 {
                        return Some(format!("@0x{id:08x}"));
                    }
                    if !rname.is_empty() {
                        return Some(format!("@{rname}"));
                    }
                }
            }
            // Item.str = 2 (String { value = 1 })
            (2, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some(s) = parse_single_string_field1(sub) {
                    return Some(s);
                }
            }
            // Item.raw_str = 3
            (3, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some(s) = parse_single_string_field1(sub) {
                    return Some(s);
                }
            }
            // Item.file = 5 (FileReference { path = 1 })
            (5, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some(s) = parse_single_string_field1(sub) {
                    return Some(s);
                }
            }
            // Item.prim = 7 (Primitive)
            (7, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some(s) = parse_proto_primitive(sub) {
                    return Some(s);
                }
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    None
}

fn parse_proto_reference(bytes: &[u8]) -> Option<(u32, String)> {
    let mut id = 0u32;
    let mut name = String::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            (2, 0) => id = read_varint(bytes, &mut pos)? as u32,
            (3, 2) => name = String::from_utf8_lossy(read_bytes(bytes, &mut pos)?).into_owned(),
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    Some((id, name))
}

fn parse_proto_primitive(bytes: &[u8]) -> Option<String> {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // int_decimal_value = 4
            (4, 0) => return Some(format!("{}", read_varint(bytes, &mut pos)? as i32)),
            // int_hexadecimal_value = 5
            (5, 0) => return Some(format!("0x{:x}", read_varint(bytes, &mut pos)? as u32)),
            // boolean_value = 6
            (6, 0) => {
                return Some(
                    if read_varint(bytes, &mut pos)? != 0 {
                        "true"
                    } else {
                        "false"
                    }
                    .to_string(),
                )
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    None
}

fn parse_single_string_field1(bytes: &[u8]) -> Option<String> {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            (1, 2) => return Some(String::from_utf8_lossy(read_bytes(bytes, &mut pos)?).into_owned()),
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    None
}

/// 按资源 ID (`0xPPTTIIII`) 或资源名 (`string/app_name`) 从 `base/resources.pb` 查找值
pub fn lookup_proto_resources(
    pb: &[u8],
    target_id: Option<u32>,
    target_name: Option<(&str, &str)>,
) -> Vec<ProtoResourceValue> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < pb.len() {
        let (field, wire) = match read_tag(pb, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            // ResourceTable.package = 2 (repeated Package)
            (2, 2) => {
                if let Ok(sub) = read_bytes(pb, &mut pos).ok_or(()) {
                    scan_pb_package(sub, target_id, target_name, &mut out);
                }
            }
            _ => {
                if skip_field(pb, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }
    out
}

fn scan_pb_package(
    pkg: &[u8],
    target_id: Option<u32>,
    target_name: Option<(&str, &str)>,
    out: &mut Vec<ProtoResourceValue>,
) {
    let mut pkg_id = 0u32;
    let mut types_slices = Vec::new();
    let mut pos = 0usize;

    while pos < pkg.len() {
        let (field, wire) = match read_tag(pkg, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            // Package.package_id = 1 (PackageId { id = 1 })
            (1, 2) => {
                if let Some(sub) = read_bytes(pkg, &mut pos) {
                    pkg_id = read_nested_u32_field1(sub).unwrap_or(0);
                }
            }
            // Package.type = 3 (repeated Type)
            (3, 2) => {
                if let Some(sub) = read_bytes(pkg, &mut pos) {
                    types_slices.push(sub);
                }
            }
            _ => {
                if skip_field(pkg, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }

    if let Some(tid) = target_id {
        if ((tid >> 24) & 0xFF) != pkg_id {
            return;
        }
    }

    for tslice in types_slices {
        scan_pb_type(tslice, target_id, target_name, out);
    }
}

fn scan_pb_type(
    ty: &[u8],
    target_id: Option<u32>,
    target_name: Option<(&str, &str)>,
    out: &mut Vec<ProtoResourceValue>,
) {
    let mut type_id = 0u32;
    let mut type_name = String::new();
    let mut entries = Vec::new();
    let mut pos = 0usize;

    while pos < ty.len() {
        let (field, wire) = match read_tag(ty, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            (1, 2) => {
                if let Some(sub) = read_bytes(ty, &mut pos) {
                    type_id = read_nested_u32_field1(sub).unwrap_or(0);
                }
            }
            (2, 2) => {
                if let Some(sub) = read_bytes(ty, &mut pos) {
                    type_name = String::from_utf8_lossy(sub).into_owned();
                }
            }
            (3, 2) => {
                if let Some(sub) = read_bytes(ty, &mut pos) {
                    entries.push(sub);
                }
            }
            _ => {
                if skip_field(ty, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }

    if let Some(tid) = target_id {
        if ((tid >> 16) & 0xFF) != type_id {
            return;
        }
    }
    if let Some((want_type, _)) = target_name {
        if type_name != want_type {
            return;
        }
    }

    for eslice in entries {
        scan_pb_entry(eslice, target_id, target_name, out);
    }
}

fn scan_pb_entry(
    entry: &[u8],
    target_id: Option<u32>,
    target_name: Option<(&str, &str)>,
    out: &mut Vec<ProtoResourceValue>,
) {
    let mut entry_id = 0u32;
    let mut entry_name = String::new();
    let mut cfg_values = Vec::new();
    let mut pos = 0usize;

    while pos < entry.len() {
        let (field, wire) = match read_tag(entry, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            (1, 2) => {
                if let Some(sub) = read_bytes(entry, &mut pos) {
                    entry_id = read_nested_u32_field1(sub).unwrap_or(0);
                }
            }
            (2, 2) => {
                if let Some(sub) = read_bytes(entry, &mut pos) {
                    entry_name = String::from_utf8_lossy(sub).into_owned();
                }
            }
            // Entry.config_value = 5 (repeated ConfigValue)
            (5, 2) => {
                if let Some(sub) = read_bytes(entry, &mut pos) {
                    cfg_values.push(sub);
                }
            }
            _ => {
                if skip_field(entry, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }

    let id_match = target_id.map_or(false, |tid| (tid & 0xFFFF) == entry_id);
    let name_match = target_name.map_or(false, |(_, want_name)| entry_name == want_name);
    if !id_match && !name_match {
        return;
    }

    for cv in cfg_values {
        if let Some(v) = parse_pb_config_value(cv) {
            out.push(v);
        }
    }
}

fn parse_pb_config_value(bytes: &[u8]) -> Option<ProtoResourceValue> {
    let mut locale = String::new();
    let mut density = 0u32;
    let mut text = None;
    let mut file_path = None;
    let mut pos = 0usize;

    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // ConfigValue.config = 1 (Configuration { locale = 4, density = 14 })
            (1, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                let (l, d) = parse_pb_configuration(sub);
                locale = l;
                density = d;
            }
            // ConfigValue.value = 2 (Value { item = 4 })
            (2, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                let (t, f) = parse_pb_value(sub);
                text = t;
                file_path = f;
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }

    if text.is_some() || file_path.is_some() {
        Some(ProtoResourceValue {
            locale,
            density,
            text,
            file_path,
        })
    } else {
        None
    }
}

fn parse_pb_configuration(bytes: &[u8]) -> (String, u32) {
    let mut locale = String::new();
    let mut density = 0u32;
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = match read_tag(bytes, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            (4, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    locale = String::from_utf8_lossy(sub).into_owned();
                }
            }
            (14, 0) => {
                if let Some(v) = read_varint(bytes, &mut pos) {
                    density = v as u32;
                }
            }
            _ => {
                if skip_field(bytes, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }
    (locale, density)
}

fn parse_pb_value(bytes: &[u8]) -> (Option<String>, Option<String>) {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = match read_tag(bytes, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            // Value.item = 4 (Item)
            (4, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    return parse_pb_item_text_or_file(sub);
                }
            }
            _ => {
                if skip_field(bytes, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }
    (None, None)
}

fn parse_pb_item_text_or_file(bytes: &[u8]) -> (Option<String>, Option<String>) {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = match read_tag(bytes, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            // Item.str = 2 / raw_str = 3
            (2, 2) | (3, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    return (parse_single_string_field1(sub), None);
                }
            }
            // Item.file = 5 (FileReference { path = 1 })
            (5, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    return (None, parse_single_string_field1(sub));
                }
            }
            _ => {
                if skip_field(bytes, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }
    (None, None)
}

fn read_nested_u32_field1(bytes: &[u8]) -> Option<u32> {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        if field == 1 && wire == 0 {
            return Some(read_varint(bytes, &mut pos)? as u32);
        }
        skip_field(bytes, &mut pos, wire)?;
    }
    None
}

// ----------------- 基础 Protobuf Wire Format 读取工具 -----------------

fn read_varint(bytes: &[u8], pos: &mut usize) -> Option<u64> {
    let mut result = 0u64;
    let mut shift = 0u32;
    while *pos < bytes.len() && shift < 64 {
        let b = bytes[*pos];
        *pos += 1;
        result |= ((b & 0x7F) as u64) << shift;
        if (b & 0x80) == 0 {
            return Some(result);
        }
        shift += 7;
    }
    None
}

fn read_tag(bytes: &[u8], pos: &mut usize) -> Option<(u32, u8)> {
    let v = read_varint(bytes, pos)?;
    Some(((v >> 3) as u32, (v & 0x07) as u8))
}

fn read_bytes<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a [u8]> {
    let len = read_varint(bytes, pos)? as usize;
    let end = pos.checked_add(len)?;
    if end > bytes.len() {
        return None;
    }
    let slice = &bytes[*pos..end];
    *pos = end;
    Some(slice)
}

fn skip_field(bytes: &[u8], pos: &mut usize, wire: u8) -> Option<()> {
    match wire {
        0 => {
            read_varint(bytes, pos)?;
            Some(())
        }
        1 => {
            *pos = pos.checked_add(8)?;
            if *pos <= bytes.len() {
                Some(())
            } else {
                None
            }
        }
        2 => {
            read_bytes(bytes, pos)?;
            Some(())
        }
        5 => {
            *pos = pos.checked_add(4)?;
            if *pos <= bytes.len() {
                Some(())
            } else {
                None
            }
        }
        _ => None,
    }
}
