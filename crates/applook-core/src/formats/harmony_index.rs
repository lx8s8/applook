//! OpenHarmony `resources.index`（RestoolV2）轻量解析：按资源 ID 反查字符串资源值
//!
//! 结构（经 Legado / 多个 HAP 实测归纳）：
//! - 索引记录：`[id u32][data_offset u32][name_len u32][name bytes]`
//! - 数据记录（位于 `data_offset`）：`[id u32][size u32][count u32]` 后接 `count` 组
//!   `[limit_key_index u32][value_offset u32]`
//! - 字符串值（位于 `value_offset`）：`[len u16][utf8 bytes]`

/// 根据资源 ID（如 `app.labelId`）读取其首个配置下的字符串值
pub fn lookup_string(index: &[u8], id: u32) -> Option<String> {
    if index.len() < 64 || !index.starts_with(b"Restool") {
        return None;
    }

    // 1. 定位索引记录（同一 id 可能出现在多处，要求后续为合法资源名）
    let mut data_off: Option<usize> = None;
    let target = id.to_le_bytes();
    let mut i = 24usize; // 跳过 IndexHeader
    while i + 12 <= index.len() {
        if index[i..i + 4] == target {
            let off = u32::from_le_bytes(index[i + 4..i + 8].try_into().ok()?) as usize;
            let name_len = u32::from_le_bytes(index[i + 8..i + 12].try_into().ok()?) as usize;
            if (1..=96).contains(&name_len)
                && i + 12 + name_len <= index.len()
                && index[i + 12..i + 12 + name_len]
                    .iter()
                    .all(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'.')
                && off + 12 <= index.len()
            {
                data_off = Some(off);
                break;
            }
        }
        i += 1;
    }
    let off = data_off?;

    // 2. 校验数据记录头并取第一个配置对应的值偏移
    if index[off..off + 4] != target {
        return None;
    }
    let size = u32::from_le_bytes(index[off + 4..off + 8].try_into().ok()?) as usize;
    let count = u32::from_le_bytes(index[off + 8..off + 12].try_into().ok()?) as usize;
    if count == 0 || size < 12 + count * 8 {
        return None;
    }

    // 3. 多配置时优先取 key 索引最小者（通常为 base 默认配置）
    let mut best: Option<(u32, usize)> = None;
    for k in 0..count.min(32) {
        let p = off + 12 + k * 8;
        if p + 8 > index.len() {
            break;
        }
        let key = u32::from_le_bytes(index[p..p + 4].try_into().ok()?);
        let voff = u32::from_le_bytes(index[p + 4..p + 8].try_into().ok()?) as usize;
        if best.map_or(true, |(bk, _)| key < bk) {
            best = Some((key, voff));
        }
    }
    let (_, voff) = best?;
    if voff + 2 > index.len() {
        return None;
    }
    let len = u16::from_le_bytes(index[voff..voff + 2].try_into().ok()?) as usize;
    let bytes = index.get(voff + 2..voff + 2 + len)?;
    let text = String::from_utf8_lossy(bytes)
        .trim_end_matches('\0')
        .trim()
        .to_string();
    (!text.is_empty()).then_some(text)
}
