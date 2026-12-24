//! Android App Bundle (.aab) 专用的 Protobuf Manifest & ResourceTable 纯 Rust 解码器
//! 严格遵循 AOSP frameworks/base/tools/aapt2/Resources.proto 与 Configuration.proto 官方字段编号。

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
    /// 若该条目本身是别名引用（如 @drawable/xxx -> @mipmap/ic_launcher），记录指向的资源 ID 或名称
    pub ref_id: Option<u32>,
    pub ref_name: Option<String>,
    /// 若该条目为颜色值（#AARRGGBB）
    pub color: Option<u32>,
}

/// 解析 AAB 中 `base/manifest/AndroidManifest.xml` 或 Adaptive Icon XML (aapt.pb.XmlNode)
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
            // XmlElement.name = 3 (AOSP Resources.proto: 1=namespace_declaration, 2=namespace_uri, 3=name, 4=attribute, 5=child)
            (3, 2) => {
                let s = read_bytes(bytes, &mut pos)?;
                elem.name = String::from_utf8_lossy(s).into_owned();
            }
            // XmlElement.attribute = 4 (repeated XmlAttribute)
            (4, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                if let Some((k, v)) = parse_proto_xml_attr(sub) {
                    if !k.is_empty() {
                        elem.attrs.insert(k, v);
                    }
                }
            }
            // XmlElement.child = 5 (repeated XmlNode)
            (5, 2) => {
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
    let mut resource_id = 0u32;
    let mut compiled_value: Option<String> = None;
    let mut pos = 0usize;

    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // XmlAttribute: 1=namespace_uri, 2=name, 3=value, 4=source, 5=resource_id, 6=compiled_item
            (2, 2) => {
                name = String::from_utf8_lossy(read_bytes(bytes, &mut pos)?).into_owned();
            }
            (3, 2) => {
                raw_value = String::from_utf8_lossy(read_bytes(bytes, &mut pos)?).into_owned();
            }
            (5, 0) => {
                resource_id = read_varint(bytes, &mut pos)? as u32;
            }
            (6, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                compiled_value = parse_proto_item_as_string(sub);
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }

    // 若属性名被资源混淆或缺失，回退使用标准框架 resource_id 映射
    if name.is_empty() && resource_id != 0 {
        if let Some(known) = known_proto_attr(resource_id) {
            name = known.to_string();
        }
    }

    // 优先取 compiled_item（因为 AndroidManifest.xml 的 @mipmap/ic_launcher 在 AAB 里常把精确资源 ID 放在 compiled_item.ref 中）
    let val = match (compiled_value, raw_value.is_empty()) {
        (Some(cv), _) if !cv.is_empty() => cv,
        (_, false) => raw_value,
        _ => String::new(),
    };
    Some((name, val))
}

fn known_proto_attr(res_id: u32) -> Option<&'static str> {
    match res_id {
        0x01010001 => Some("label"),
        0x01010002 => Some("icon"),
        0x01010003 => Some("name"),
        0x0101000f => Some("debuggable"),
        0x01010010 => Some("exported"),
        0x01010014 => Some("drawable"),
        0x0101020c => Some("minSdkVersion"),
        0x0101021b => Some("versionCode"),
        0x0101021c => Some("versionName"),
        0x01010270 => Some("targetSdkVersion"),
        0x01010280 => Some("allowBackup"),
        0x0101028e => Some("required"),
        0x010104ea => Some("extractNativeLibs"),
        0x010104ec => Some("usesCleartextTraffic"),
        0x0101052c => Some("roundIcon"),
        0x01010572 => Some("compileSdkVersion"),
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

fn parse_proto_item_as_string(bytes: &[u8]) -> Option<String> {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // Item.ref = 1 (Reference { type = 1, id = 2, name = 3 })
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
            // Item.str = 2 / raw_str = 3 / styled_str = 4
            (2, 2) | (3, 2) | (4, 2) => {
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
            // AOSP Resources.proto Primitive:
            // float_value = 2 (fixed32), dimension_value = 3 (varint/fixed32),
            // int_decimal_value = 6, int_hexadecimal_value = 7, boolean_value = 8,
            // color_argb8 = 9, color_rgb8 = 10, color_argb4 = 11, color_rgb4 = 12 (all varint or fixed32)
            (2, 5) => {
                let raw = read_fixed32(bytes, &mut pos)?;
                return Some(format!("{}", f32::from_bits(raw)));
            }
            (3, 0) => {
                let raw = read_varint(bytes, &mut pos)? as u32;
                return Some(format!("{:.2}", super::android_axml::decode_android_complex(raw)));
            }
            (6, 0) => return Some(format!("{}", read_varint(bytes, &mut pos)? as i32)),
            (7, 0) => return Some(format!("0x{:x}", read_varint(bytes, &mut pos)? as u32)),
            (8, 0) => {
                return Some(
                    if read_varint(bytes, &mut pos)? != 0 {
                        "true"
                    } else {
                        "false"
                    }
                    .to_string(),
                )
            }
            (9 | 10 | 11 | 12, 0) => {
                let c = read_varint(bytes, &mut pos)? as u32;
                return Some(format!("#{c:08x}"));
            }
            (9 | 10 | 11 | 12, 5) => {
                let c = read_fixed32(bytes, &mut pos)?;
                return Some(format!("#{c:08x}"));
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    None
}

fn parse_proto_primitive_color(bytes: &[u8]) -> Option<u32> {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            (9 | 10 | 11 | 12, 0) => return Some(read_varint(bytes, &mut pos)? as u32),
            (9 | 10 | 11 | 12, 5) => return Some(read_fixed32(bytes, &mut pos)?),
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }
    None
}

fn read_fixed32(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    let end = pos.checked_add(4)?;
    let slice: [u8; 4] = bytes.get(*pos..end)?.try_into().ok()?;
    *pos = end;
    Some(u32::from_le_bytes(slice))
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

/// 按资源 ID (`0xPPTTIIII`) 或资源名 (`mipmap/ic_launcher`) 从 `base/resources.pb` 查找值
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
                if let Some(sub) = read_bytes(pb, &mut pos) {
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
            // AOSP Resources.proto: Entry.config_value = 6 (5 是 overlayable_item)
            (6, 2) => {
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
    let mut ref_id = None;
    let mut ref_name = None;
    let mut color = None;
    let mut pos = 0usize;

    while pos < bytes.len() {
        let (field, wire) = read_tag(bytes, &mut pos)?;
        match (field, wire) {
            // ConfigValue.config = 1
            (1, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                let (l, d) = parse_pb_configuration(sub);
                locale = l;
                density = d;
            }
            // ConfigValue.value = 2
            (2, 2) => {
                let sub = read_bytes(bytes, &mut pos)?;
                let (t, f, rid, rname, col) = parse_pb_value(sub);
                text = t;
                file_path = f;
                ref_id = rid;
                ref_name = rname;
                color = col;
            }
            _ => skip_field(bytes, &mut pos, wire)?,
        }
    }

    if text.is_some() || file_path.is_some() || ref_id.is_some() || ref_name.is_some() || color.is_some() {
        Some(ProtoResourceValue {
            locale,
            density,
            text,
            file_path,
            ref_id,
            ref_name,
            color,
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
            // AOSP Configuration.proto: locale = 3, density = 18
            (3, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    locale = String::from_utf8_lossy(sub).into_owned();
                }
            }
            (18, 0) => {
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

fn parse_pb_value(
    bytes: &[u8],
) -> (
    Option<String>,
    Option<String>,
    Option<u32>,
    Option<String>,
    Option<u32>,
) {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = match read_tag(bytes, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            // Value.item = 4
            (4, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    return parse_pb_item_payload(sub);
                }
            }
            _ => {
                if skip_field(bytes, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }
    (None, None, None, None, None)
}

fn parse_pb_item_payload(
    bytes: &[u8],
) -> (
    Option<String>,
    Option<String>,
    Option<u32>,
    Option<String>,
    Option<u32>,
) {
    let mut pos = 0usize;
    while pos < bytes.len() {
        let (field, wire) = match read_tag(bytes, &mut pos) {
            Some(v) => v,
            None => break,
        };
        match (field, wire) {
            // Item.ref = 1
            (1, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    if let Some((id, rname)) = parse_proto_reference(sub) {
                        let rid = (id != 0).then_some(id);
                        let rn = (!rname.is_empty()).then_some(rname);
                        return (None, None, rid, rn, None);
                    }
                }
            }
            // Item.str = 2 / raw_str = 3 / styled_str = 4
            (2, 2) | (3, 2) | (4, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    return (parse_single_string_field1(sub), None, None, None, None);
                }
            }
            // Item.file = 5 (FileReference { path = 1 })
            (5, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    return (None, parse_single_string_field1(sub), None, None, None);
                }
            }
            // Item.prim = 7（颜色资源如 @color/ic_launcher_background）
            (7, 2) => {
                if let Some(sub) = read_bytes(bytes, &mut pos) {
                    if let Some(c) = parse_proto_primitive_color(sub) {
                        return (None, None, None, None, Some(c));
                    }
                }
            }
            _ => {
                if skip_field(bytes, &mut pos, wire).is_none() {
                    break;
                }
            }
        }
    }
    (None, None, None, None, None)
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
