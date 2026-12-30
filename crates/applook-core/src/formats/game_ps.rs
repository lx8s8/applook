//! PlayStation 游戏包纯 Rust 离线解析器：
//! - PS5 PKG（FIH / LIH Backport / Retail Stub 与分卷检测）
//! - PS4 PKG（CNT 容器，OFC 官方 / FPKG 伪造识别）
//! - PS3 NPDRM PKG（Retail AES-128-CTR 与 Debug SHA1-XOR 解密）
//! - PS5 exFAT 游戏镜像（只读 FAT 遍历 `sce_sys/param.json`、`icon0.png`、`pic1.png`、奖杯）
//! - 奖杯解析：`trophy00.ucp`（PS5）与 `trophy00.trp`（PS4/PS5，支持明文与 ESFM 解密 + 图标提取）

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use base64::Engine;
use roxmltree::Document;
use sha1::{Digest, Sha1};

use super::aes128::Aes128;
use crate::icon::normalize_icon_to_png;
use crate::model::{
    format_bytes, GameEntryInfo, GameMediaImage, GamePackageInfo, KeyValue, PackageInfo,
    PackageKind, SizeSegment, TrophyItem, TrophySummary,
};

pub const CNT_MAGIC: &[u8; 4] = b"\x7fCNT";
pub const FIH_MAGIC: &[u8; 4] = b"\x7fFIH";
pub const LIH_MAGIC: &[u8; 4] = b"\x7fLIH";
pub const PS3_MAGIC: &[u8; 4] = b"\x7fPKG";
const TRP_MAGIC: &[u8; 4] = b"\xdc\xa2M\x00";
const UCP_MAGIC: &[u8; 4] = b"\xb2(\xc6\x0a";

/// PS3 NPDRM 公共静态 AES-128 密钥
const PS3_RETAIL_KEY: [u8; 16] = [
    0x2e, 0x7b, 0x71, 0xd7, 0xc9, 0xc9, 0xa1, 0x4e,
    0xa3, 0x22, 0x1f, 0x18, 0x88, 0x28, 0xb8, 0xf8,
];

/// PS4/PS5 奖杯 ESFM 公共 Trophy_Key（psdevwiki）
const TRP_TROPHY_KEY: [u8; 16] = [
    0x21, 0xf4, 0x1a, 0x6b, 0xad, 0x8a, 0x1d, 0x3e,
    0xca, 0x7a, 0xd5, 0x86, 0xc1, 0x01, 0xb7, 0xa9,
];

const MAX_PARAM_BYTES: u64 = 1024 * 1024;
const MAX_MEDIA_BYTES: u64 = 32 * 1024 * 1024;
const MAX_TROPHY_BYTES: u64 = 64 * 1024 * 1024;
const MAX_EXTRACT_ENTRY_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
/// 解析 PS4/PS5 CNT 容器中单个文件条目并提取参数、封面与奖杯
struct CntEntry {
    id: u32,
    name_off: u32,
    size: u64,
    name: String,
    abs_off: u64,
}

/// 通过文件头前 16 字节精准区分 `.pkg` 归属（macOS XAR vs PS5 vs PS4 vs PS3）
pub fn sniff_pkg_kind_from_head(head: &[u8]) -> PackageKind {
    if head.len() >= 4 {
        if &head[0..4] == FIH_MAGIC || &head[0..4] == LIH_MAGIC {
            return PackageKind::Ps5Pkg;
        }
        if &head[0..4] == CNT_MAGIC {
            return PackageKind::Ps4Pkg;
        }
        if &head[0..4] == PS3_MAGIC {
            return PackageKind::Ps3Pkg;
        }
    }
    if head.len() >= 11 && &head[3..11] == b"EXFAT   " {
        return PackageKind::Ps5Exfat;
    }
    PackageKind::Pkg
}

/// 更新 `PackageInfo` 的种类元信息（当 `.pkg` 经魔数细分后同步 badge / platform / label）
fn set_package_kind(info: &mut PackageInfo, kind: PackageKind) {
    info.kind = kind;
    info.kind_label = kind.display_label().to_string();
    info.badge = kind.badge().to_string();
    info.platform = kind.platform().to_string();
}

/// 解析 PS4/PS5 `.pkg`（自动识别 FIH / LIH / CNT / Split Part Stub）
pub fn inspect_ps4_or_ps5_pkg(path: &Path, info: &mut PackageInfo) {
    let Ok(mut file) = File::open(path) else {
        info.warnings.push("无法打开 PlayStation PKG 文件".to_string());
        return;
    };
    let mut head = [0u8; 256];
    let nread = file.read(&mut head).unwrap_or(0);
    if nread < 0x80 {
        info.warnings.push("PKG 文件不完整".to_string());
        return;
    }

    let magic = &head[0..4];
    if magic == FIH_MAGIC || magic == LIH_MAGIC {
        set_package_kind(info, PackageKind::Ps5Pkg);
        let is_lih = magic == LIH_MAGIC;
        let emb_off = u64_le(&head, if is_lih { 0x30 } else { 0x58 });
        let signed_flag = head[5];
        let pfs_off = u64_le(&head, 0x10);
        let pfs_size = u64_le(&head, 0x18);

        if file.seek(SeekFrom::Start(emb_off)).is_ok() {
            let mut chdr = [0u8; 0x80];
            if file.read_exact(&mut chdr).is_ok() && &chdr[0..4] == CNT_MAGIC {
                let is_official = !is_lih && signed_flag == 0x80;
                let container = if is_lih {
                    "PS5 (LIH backport)"
                } else {
                    "PS5 (finalized FIH)"
                };
                let dist = if is_lih {
                    "Backport (LIH)"
                } else if is_official {
                    "OFC (Official)"
                } else {
                    "FPKG (Fake)"
                };
                inspect_cnt_container(
                    &mut file,
                    emb_off,
                    &chdr,
                    true,
                    container,
                    dist,
                    Some(is_official),
                    if !is_lih && pfs_size > 0 {
                        Some((pfs_off, pfs_size))
                    } else {
                        None
                    },
                    path,
                    info,
                );
                return;
            }
        }
        // 加密 PS5 零售包（metadata tail 不可直接读取或分卷残缺）
        inspect_ps5_retail_stub(path, &head[..nread], info);
        return;
    }

    if magic == CNT_MAGIC {
        set_package_kind(info, PackageKind::Ps4Pkg);
        let pkg_type = u32_be(&head, 0x04);
        let is_official = (pkg_type & 0x8000_0000) != 0;
        let dist = if is_official {
            "OFC (Official)"
        } else {
            "FPKG (Fake)"
        };
        let mut chdr = [0u8; 0x80];
        chdr.copy_from_slice(&head[0..0x80]);
        inspect_cnt_container(
            &mut file,
            0,
            &chdr,
            false,
            "PS4 (CNT)",
            dist,
            Some(is_official),
            None,
            path,
            info,
        );
        return;
    }

    info.warnings.push("无法识别的 PlayStation PKG 格式".to_string());
}

#[allow(clippy::too_many_arguments)]
fn inspect_cnt_container<R: Read + Seek>(
    reader: &mut R,
    base: u64,
    chdr: &[u8; 0x80],
    is_ps5_wrapper: bool,
    container_label: &str,
    distribution: &str,
    is_official: Option<bool>,
    pfs_range: Option<(u64, u64)>,
    path: &Path,
    info: &mut PackageInfo,
) {
    let entry_count = u32_be(chdr, 0x10) as usize;
    let sc_entry_count = u16_be(chdr, 0x14) as usize;
    let entry_table_off = u32_be(chdr, 0x18) as u64;
    let hdr_cid = read_c_ascii(&chdr[0x40..0x70]);

    let entries = parse_cnt_entries(reader, base, entry_count.min(20_000), entry_table_off);

    let mut game = GamePackageInfo {
        console: if is_ps5_wrapper {
            "PS5".to_string()
        } else {
            "PS4".to_string()
        },
        container: Some(container_label.to_string()),
        distribution: Some(distribution.to_string()),
        is_official,
        entry_count: Some(entries.len()),
        ..Default::default()
    };

    if let Some((poff, psize)) = pfs_range {
        game.pfs_image_summary = Some(format!("{} @ {poff:#x}", format_bytes(psize)));
    }

    // 1. 优先解析 param.json (PS5) 或 param.sfo (PS4)
    let param_json_entry = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("param.json") || e.id == 0x2000)
        .cloned();
    let param_sfo_entry = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("param.sfo") || e.id == 0x1000)
        .cloned();

    let mut np_comm_hint: Option<String> = None;

    if let Some(pj) = param_json_entry {
        if pj.size > 0 && pj.size <= MAX_PARAM_BYTES {
            if let Some(raw) = read_range(reader, pj.abs_off, pj.size) {
                if let Ok(json_val) = serde_json::from_slice::<serde_json::Value>(&raw) {
                    apply_param_json(&json_val, &hdr_cid, info, &mut game);
                    if !is_ps5_wrapper {
                        set_package_kind(info, PackageKind::Ps5Pkg);
                        game.console = "PS5".to_string();
                        game.container = Some("PS5 (CNT)".to_string());
                    }
                }
            }
        }
    } else if let Some(sfo_e) = param_sfo_entry {
        if sfo_e.size > 0 && sfo_e.size <= MAX_PARAM_BYTES {
            if let Some(raw) = read_range(reader, sfo_e.abs_off, sfo_e.size) {
                let sfo = parse_sfo(&raw);
                apply_param_sfo(&sfo, &hdr_cid, path, info, &mut game);
                if is_official == Some(false) {
                    info.extra_fields.push(KeyValue {
                        key: "Passcode".to_string(),
                        value: "00000000000000000000000000000000 (FPKG default)".to_string(),
                    });
                }
            }
        }
    }

    // 回退补全 Content ID / Title ID / Region
    if game.content_id.is_none() && !hdr_cid.is_empty() {
        game.content_id = Some(hdr_cid.clone());
    }
    if game.title_id.is_none() {
        let tid = game
            .content_id
            .as_deref()
            .and_then(tid_from_cid)
            .or_else(|| tid_from_filename(path));
        game.title_id = tid;
    }
    if game.region.is_none() {
        if let Some(cid) = game.content_id.as_deref() {
            let (full, short) = region_from_cid(cid);
            if !full.is_empty() {
                game.region = Some(full.to_string());
                game.region_short = Some(short.to_string());
            }
        }
    }

    // 2. 扫描 nptitle.dat / npbind.dat 获取 NPWRxxxxx_00（用于 PS4 奖杯 ESFM 解密）
    for e in &entries {
        let lower = e.name.to_ascii_lowercase();
        if (lower.ends_with("nptitle.dat") || lower.ends_with("npbind.dat") || e.id == 0x0402)
            && e.size > 0
            && e.size <= 64 * 1024
        {
            if let Some(raw) = read_range(reader, e.abs_off, e.size) {
                if let Some(np) = find_npwr_id(&raw) {
                    np_comm_hint = Some(np);
                    break;
                }
            }
        }
    }

    // 3. 提取封面 icon0.png 与背景 pic0.png / pic1.png / pic2.png（支持 4K 大图，最多前 16 张）
    let mut media_candidates: Vec<&CntEntry> = entries
        .iter()
        .filter(|e| {
            let l = e.name.to_ascii_lowercase();
            (l.ends_with(".png") || l.ends_with(".jpg") || l.ends_with(".jpeg"))
                && e.size > 64
                && e.size <= MAX_MEDIA_BYTES
        })
        .collect();
    media_candidates.sort_by_key(|e| {
        let l = e.name.to_ascii_lowercase();
        if l == "icon0.png" || l.ends_with("/icon0.png") {
            0u8
        } else if l == "pic1.png" || l.ends_with("/pic1.png") {
            1
        } else if l == "pic0.png" || l.ends_with("/pic0.png") {
            2
        } else if l == "pic2.png" || l.ends_with("/pic2.png") {
            3
        } else if l.contains("shareoverlay") {
            4
        } else {
            5
        }
    });

    for e in media_candidates.into_iter().take(16) {
        if let Some(raw) = read_range(reader, e.abs_off, e.size) {
            let l = e.name.to_ascii_lowercase();
            if (l == "icon0.png" || l.ends_with("/icon0.png") || e.id == 0x1200)
                && info.icon_png_bytes.is_none()
            {
                info.icon_png_bytes = Some(raw.clone());
            }
            if let Some(media) = encode_media_image(&e.name, &raw, 1080) {
                if game.background_png_base64.is_none()
                    && (l == "pic1.png"
                        || l.ends_with("/pic1.png")
                        || l == "pic0.png"
                        || l.ends_with("/pic0.png")
                        || l == "pic2.png"
                        || l.ends_with("/pic2.png"))
                {
                    game.background_png_base64 = Some(
                        encode_media_image(&e.name, &raw, 420)
                            .map(|bg| bg.png_base64)
                            .unwrap_or_else(|| media.png_base64.clone()),
                    );
                }
                game.media_images.push(media);
            }
        }
    }

    // 4. 解析奖杯（优先 PS5 trophy*.ucp 并避开 uds00.ucp，其次 PS4/PS5 trophy*.trp）
    let mut ucp_candidates: Vec<&CntEntry> = entries
        .iter()
        .filter(|e| {
            let l = e.name.to_ascii_lowercase();
            (l.ends_with(".ucp") || e.id == 0x1480)
                && e.size > 0
                && e.size <= MAX_TROPHY_BYTES
        })
        .collect();
    ucp_candidates.sort_by_key(|e| {
        let l = e.name.to_ascii_lowercase();
        if l.contains("trophy") || e.id == 0x1480 {
            0u8
        } else if l.contains("uds") {
            2
        } else {
            1
        }
    });
    for ucp_entry in ucp_candidates {
        if let Some(raw) = read_range(reader, ucp_entry.abs_off, ucp_entry.size) {
            if let Some(tr) = parse_ucp_trophies(&raw) {
                game.trophies = Some(tr);
                break;
            }
        }
    }
    if game.trophies.is_none() {
        if let Some(trp_entry) = entries
            .iter()
            .find(|e| e.name.to_ascii_lowercase().ends_with(".trp") && e.size > 0 && e.size <= MAX_TROPHY_BYTES)
        {
            if let Some(raw) = read_range(reader, trp_entry.abs_off, trp_entry.size) {
                game.trophies = parse_trp_trophies(&raw, np_comm_hint.as_deref());
            }
        }
    }

    // 5. 文件列表与体积构成统计
    let mut acc: BTreeMap<&'static str, (&'static str, u64)> = BTreeMap::new();
    let mut total_tracked = 0u64;
    if let Some((_, psize)) = pfs_range {
        if psize > 0 {
            acc.insert("binary", ("PFS Game Image", psize));
            total_tracked = total_tracked.saturating_add(psize);
        }
    }
    for e in &entries {
        if e.name.is_empty() && e.size == 0 {
            continue;
        }
        let display_name = if e.name.is_empty() {
            format!("entry_{:#06x}", e.id)
        } else {
            e.name.clone()
        };
        let lower = display_name.to_ascii_lowercase();
        let codec = if lower.ends_with(".dds") {
            inspect_dds_codec(reader, e.abs_off, e.size).or_else(|| Some("DDS".to_string()))
        } else {
            infer_entry_codec(&lower)
        };
        let is_system = e.id < 0x1000 || e.id == 0x2020 || e.id == 0x2021;
        game.files.push(GameEntryInfo {
            path: display_name,
            size: e.size,
            size_human: format_bytes(e.size),
            codec,
            entry_id: Some(e.id),
            offset: Some(e.abs_off),
            is_system,
        });
        if e.size > 0 {
            let (k, l) = if lower.ends_with(".png")
                || lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".dds")
                || lower.ends_with(".at9")
            {
                ("resources", "Artwork / Audio")
            } else if lower.ends_with(".trp") || lower.ends_with(".ucp") {
                ("assets", "Trophies")
            } else if lower.contains("param.")
                || lower.ends_with(".dat")
                || lower.ends_with(".info")
                || is_system
            {
                ("other", "System Metadata")
            } else {
                ("native", "Container Entries")
            };
            let slot = acc.entry(k).or_insert((l, 0));
            slot.1 = slot.1.saturating_add(e.size);
            total_tracked = total_tracked.saturating_add(e.size);
        }
    }
    // 若外包体积远大于已知系统条目（如 PS4 CNT 主体 PFS 加密数据段），补齐 Game Payload 占比
    if info.file_size > total_tracked && (info.file_size - total_tracked) > 64 * 1024 {
        let payload = info.file_size - total_tracked;
        let slot = acc.entry("binary").or_insert(("Game Payload (PFS)", 0));
        slot.1 = slot.1.saturating_add(payload);
        total_tracked = total_tracked.saturating_add(payload);
    }
    if total_tracked > 0 {
        info.size_breakdown = finalize_size_breakdown(acc, total_tracked);
    }

    if sc_entry_count > 0 && sc_entry_count != entries.len() {
        info.extra_fields.push(KeyValue {
            key: "System Entries".to_string(),
            value: format!("{sc_entry_count} sys"),
        });
    }

    finalize_common_game_fields(path, info, game);
}

/// 解析加密 PS5 零售包或分卷 Stub（无明文 CNT 元数据时）
fn inspect_ps5_retail_stub(path: &Path, head: &[u8], info: &mut PackageInfo) {
    let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let cid = extract_cid_from_name(fname);
    let tid = cid.as_deref().and_then(tid_from_cid).or_else(|| tid_from_filename(path));
    let is_official = head.len() > 5 && head[5] == 0x80;
    let cnt_off = if head.len() >= 0x60 {
        u64_le(head, 0x58)
    } else {
        0
    };

    // 检查同目录分卷文件（xxx_0.pkg, xxx_1.pkg...）
    let mut part_note: Option<String> = None;
    let mut joined_size = info.file_size;
    if let Some((prefix, _part_idx)) = split_pkg_stem(fname) {
        if let Some(parent) = path.parent() {
            if let Ok(rd) = fs::read_dir(parent) {
                let mut sibs: Vec<(u32, u64, String)> = Vec::new();
                for ent in rd.flatten() {
                    let s = ent.file_name().to_string_lossy().into_owned();
                    if let Some((p2, idx)) = split_pkg_stem(&s) {
                        if p2.eq_ignore_ascii_case(&prefix) {
                            let sz = ent.metadata().map(|m| m.len()).unwrap_or(0);
                            sibs.push((idx, sz, s));
                        }
                    }
                }
                if sibs.len() > 1 {
                    sibs.sort_by_key(|x| x.0);
                    joined_size = sibs.iter().map(|x| x.1).sum();
                    let cur_pos = sibs
                        .iter()
                        .position(|x| x.2 == fname)
                        .map(|i| i + 1)
                        .unwrap_or(1);
                    part_note = Some(format!(
                        "Part {cur_pos} of {} (Joined {})",
                        sibs.len(),
                        format_bytes(joined_size)
                    ));
                }
            }
        }
    }

    if cnt_off > 0 && joined_size <= cnt_off {
        info.warnings
            .push("检测到分卷集合不完整（缺少尾部元数据分卷），仅展示包头摘要".to_string());
    } else {
        info.warnings
            .push("该 PS5 零售包元数据已加密，已从头部与文件名提取基础标识信息".to_string());
    }

    let (region, region_short) = cid
        .as_deref()
        .map(region_from_cid)
        .unwrap_or(("", ""));

    let mut game = GamePackageInfo {
        console: "PS5".to_string(),
        container: Some("PS5 Retail (Encrypted)".to_string()),
        title_id: tid.clone(),
        content_id: cid,
        region: if region.is_empty() { None } else { Some(region.to_string()) },
        region_short: if region_short.is_empty() {
            None
        } else {
            Some(region_short.to_string())
        },
        distribution: Some(if is_official {
            "OFC (Official)".to_string()
        } else {
            "FPKG (Fake)".to_string()
        }),
        is_official: Some(is_official),
        ..Default::default()
    };
    if let Some(pn) = part_note {
        info.extra_fields.push(KeyValue {
            key: "Split Set".to_string(),
            value: pn,
        });
    }
    if info.app_name.is_none() {
        info.app_name = tid.or_else(|| Some(fname.to_string()));
    }
    game.raw_params.push(KeyValue {
        key: "CNT_OFFSET".to_string(),
        value: format!("{cnt_off:#x}"),
    });
    finalize_common_game_fields(path, info, game);
}

/// 解析 PS3 NPDRM `.pkg`（`\x7fPKG`），纯 Rust AES-128-CTR（Retail）与 SHA1-XOR（Debug）解密
pub fn inspect_ps3_pkg(path: &Path, info: &mut PackageInfo) {
    set_package_kind(info, PackageKind::Ps3Pkg);
    let Ok(mut file) = File::open(path) else {
        info.warnings.push("无法打开 PS3 PKG 文件".to_string());
        return;
    };
    let mut hdr = [0u8; 128];
    if file.read_exact(&mut hdr).is_err() || &hdr[0..4] != PS3_MAGIC {
        info.warnings.push("无效的 PS3 PKG 文件".to_string());
        return;
    }

    let rev = u16_be(&hdr, 4);
    let pkg_type = u16_be(&hdr, 6);
    let item_count = u32_be(&hdr, 20) as usize;
    let data_off = u64_be(&hdr, 32);
    let data_size = u64_be(&hdr, 40);
    let cid = read_c_ascii(&hdr[48..96]);
    let mut qa_digest = [0u8; 16];
    qa_digest.copy_from_slice(&hdr[96..112]);
    let mut riv = [0u8; 16];
    riv.copy_from_slice(&hdr[112..128]);

    let is_retail = rev == 0x8000;
    let keymat = if is_retail { riv } else { qa_digest };

    let mut game = GamePackageInfo {
        console: "PS3".to_string(),
        container: Some(if is_retail {
            "PS3 NPDRM (Retail)".to_string()
        } else {
            "PS3 NPDRM (Debug)".to_string()
        }),
        content_id: if cid.is_empty() { None } else { Some(cid.clone()) },
        distribution: Some(if is_retail {
            "OFC (Retail)".to_string()
        } else {
            "Debug / Homebrew".to_string()
        }),
        is_official: Some(is_retail),
        ..Default::default()
    };

    if pkg_type != 1 {
        info.warnings.push(format!("未知的 PS3 PKG 类型 ({pkg_type:#x})"));
    }

    // 解密文件条目表（每条 32 字节：name_off u32, name_size u32, file_off u64, file_size u64, flags u32, pad u32）
    if item_count > 0 && item_count <= 20_000 && data_off > 0 && data_size > 0 {
        let tab_len = (item_count * 32) as u64;
        if tab_len <= data_size && tab_len <= 16 * 1024 * 1024 {
            if let Some(tab) = ps3_decrypt_slice(&mut file, data_off, is_retail, &keymat, 0, tab_len as usize) {
                let mut recs: Vec<(String, u64, u64, u32)> = Vec::new();
                for i in 0..item_count {
                    let b = &tab[i * 32..(i + 1) * 32];
                    let no = u32_be(b, 0) as u64;
                    let ns = u32_be(b, 4) as u64;
                    let fo = u64_be(b, 8);
                    let fs = u64_be(b, 16);
                    let fl = u32_be(b, 24);
                    if ns == 0 || ns > 512 || no + ns > data_size || fo + fs > data_size {
                        continue;
                    }
                    let nm = ps3_decrypt_slice(&mut file, data_off, is_retail, &keymat, no, ns as usize)
                        .map(|raw| String::from_utf8_lossy(&raw).trim_end_matches('\0').to_string())
                        .unwrap_or_default();
                    if !nm.is_empty() {
                        recs.push((nm, fo, fs, fl));
                    }
                }

                game.entry_count = Some(recs.len());
                let mut acc: BTreeMap<&'static str, (&'static str, u64)> = BTreeMap::new();
                let mut total_sz = 0u64;

                for (nm, fo, fs, fl) in &recs {
                    let is_dir = (fl & 0xFF) == 0x04;
                    if !is_dir {
                        game.files.push(GameEntryInfo {
                            path: nm.clone(),
                            size: *fs,
                            size_human: format_bytes(*fs),
                            codec: infer_entry_codec(&nm.to_ascii_lowercase()),
                            ..Default::default()
                        });
                    }
                    let upper = nm.to_ascii_uppercase();
                    if upper.ends_with("PARAM.SFO") && *fs > 0 && *fs <= MAX_PARAM_BYTES {
                        if let Some(raw) = ps3_decrypt_slice(&mut file, data_off, is_retail, &keymat, *fo, *fs as usize) {
                            let sfo = parse_sfo(&raw);
                            apply_param_sfo(&sfo, &cid, path, info, &mut game);
                            if let Some(ps3_fw) = sfo.get("PS3_SYSTEM_VER") {
                                game.required_firmware = Some(fmt_fw32(ps3_fw));
                                info.min_os = Some(format!("PS3 FW {}", fmt_fw32(ps3_fw)));
                            }
                        }
                    } else if (upper == "ICON0.PNG" || upper.ends_with("/ICON0.PNG"))
                        && *fs > 64
                        && *fs <= MAX_MEDIA_BYTES
                        && info.icon_png_bytes.is_none()
                    {
                        if let Some(raw) = ps3_decrypt_slice(&mut file, data_off, is_retail, &keymat, *fo, *fs as usize) {
                            info.icon_png_bytes = Some(raw.clone());
                            if let Some(media) = encode_media_image(nm, &raw, 512) {
                                game.media_images.push(media);
                            }
                        }
                    } else if (upper == "PIC1.PNG" || upper.ends_with("/PIC1.PNG"))
                        && *fs > 64
                        && *fs <= MAX_MEDIA_BYTES
                        && game.background_png_base64.is_none()
                    {
                        if let Some(raw) = ps3_decrypt_slice(&mut file, data_off, is_retail, &keymat, *fo, *fs as usize) {
                            if let Some(media) = encode_media_image(nm, &raw, 960) {
                                game.background_png_base64 = Some(media.png_base64.clone());
                                game.media_images.push(media);
                            }
                        }
                    }

                    if !is_dir && *fs > 0 {
                        let lower = nm.to_ascii_lowercase();
                        let (k, l) = if lower.ends_with(".self") || lower.ends_with(".bin") || lower.ends_with(".sprx") {
                            ("binary", "Executables / EBOOT")
                        } else if lower.ends_with(".png") || lower.ends_with(".at3") || lower.ends_with(".pam") {
                            ("resources", "Artwork / Media")
                        } else {
                            ("assets", "Game Data")
                        };
                        let slot = acc.entry(k).or_insert((l, 0));
                        slot.1 = slot.1.saturating_add(*fs);
                        total_sz = total_sz.saturating_add(*fs);
                    }
                }
                if total_sz > 0 {
                    info.size_breakdown = finalize_size_breakdown(acc, total_sz);
                }
            }
        }
    }

    if game.title_id.is_none() {
        game.title_id = tid_from_cid(&cid);
    }
    if game.region.is_none() {
        let (full, short) = region_from_cid(&cid);
        if !full.is_empty() {
            game.region = Some(full.to_string());
            game.region_short = Some(short.to_string());
        } else if let Some(tid) = game.title_id.as_deref() {
            if let Some((rf, rs)) = ps3_tid_region(tid) {
                game.region = Some(rf.to_string());
                game.region_short = Some(rs.to_string());
            }
        }
    }

    finalize_common_game_fields(path, info, game);
}

/// 解析 PS5 `.exfat` 游戏镜像（纯 Rust 只读 exFAT 遍历）
pub fn inspect_ps5_exfat(path: &Path, info: &mut PackageInfo) {
    set_package_kind(info, PackageKind::Ps5Exfat);
    let Ok(mut file) = File::open(path) else {
        info.warnings.push("无法打开 exFAT 镜像文件".to_string());
        return;
    };
    inspect_exfat_reader(&mut file, info.file_size, "PS5 exFAT Image", "Dump (exFAT)", path, info);
}

/// 从任意 `Read + Seek` exFAT 镜像流（原生 `.exfat` 或 `.ffpfsc` 解压虚拟视图）提取 PS5 元数据、封面与奖杯
pub(crate) fn inspect_exfat_reader<R: Read + Seek>(
    reader: &mut R,
    img_size: u64,
    container_label: &str,
    distribution_label: &str,
    path: &Path,
    info: &mut PackageInfo,
) {
    let Some(mut fs) = ExfatReader::open(reader, img_size) else {
        info.warnings.push("不是有效的 exFAT 文件系统镜像".to_string());
        return;
    };

    let mut game = GamePackageInfo {
        console: "PS5".to_string(),
        container: Some(container_label.to_string()),
        distribution: Some(distribution_label.to_string()),
        ..Default::default()
    };

    let root_items = fs.list_dir(fs.root_clus, 1 << 24, false);
    // 兼容根目录直接放 sce_sys，或包一层游戏文件夹后放 sce_sys
    let mut sce_sys_dir = root_items
        .iter()
        .find(|e| e.is_dir && e.name.eq_ignore_ascii_case("sce_sys"))
        .cloned();
    let mut top_prefix = String::new();
    let mut top_entries = root_items.clone();

    if sce_sys_dir.is_none() {
        for sub in root_items.iter().filter(|e| e.is_dir).take(6) {
            let children = fs.list_dir(sub.first_clus, sub.size, sub.no_fat);
            if let Some(found) = children
                .iter()
                .find(|e| e.is_dir && e.name.eq_ignore_ascii_case("sce_sys"))
                .cloned()
            {
                sce_sys_dir = Some(found);
                top_prefix = format!("{}/", sub.name);
                top_entries = children;
                break;
            }
        }
    }

    for item in &top_entries {
        if !item.is_dir {
            game.files.push(GameEntryInfo {
                path: format!("{top_prefix}{}", item.name),
                size: item.size,
                size_human: format_bytes(item.size),
                codec: infer_entry_codec(&item.name.to_ascii_lowercase()),
                ..Default::default()
            });
        }
    }

    if let Some(sys_dir) = sce_sys_dir {
        let sys_files = fs.list_dir(sys_dir.first_clus, sys_dir.size, sys_dir.no_fat);
        for f in &sys_files {
            if f.is_dir {
                continue;
            }
            let rel = format!("{top_prefix}sce_sys/{}", f.name);
            let lower = f.name.to_ascii_lowercase();
            game.files.push(GameEntryInfo {
                path: rel,
                size: f.size,
                size_human: format_bytes(f.size),
                codec: infer_entry_codec(&lower),
                ..Default::default()
            });

            if lower == "param.json" && f.size > 0 && f.size <= MAX_PARAM_BYTES {
                if let Some(raw) = fs.read_file(f) {
                    if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&raw) {
                        apply_param_json(&val, "", info, &mut game);
                    }
                }
            } else if lower == "icon0.png" && f.size > 64 && f.size <= MAX_MEDIA_BYTES {
                if let Some(raw) = fs.read_file(f) {
                    info.icon_png_bytes = Some(raw.clone());
                    if let Some(m) = encode_media_image("sce_sys/icon0.png", &raw, 512) {
                        game.media_images.push(m);
                    }
                }
            } else if (lower == "pic1.png" || lower == "pic0.png")
                && f.size > 64
                && f.size <= MAX_MEDIA_BYTES
            {
                if let Some(raw) = fs.read_file(f) {
                    if let Some(m) = encode_media_image(&format!("sce_sys/{}", f.name), &raw, 960) {
                        if game.background_png_base64.is_none() || lower == "pic1.png" {
                            game.background_png_base64 = Some(m.png_base64.clone());
                        }
                        game.media_images.push(m);
                    }
                }
            } else if lower.ends_with(".ucp") && f.size > 0 && f.size <= MAX_TROPHY_BYTES {
                if let Some(raw) = fs.read_file(f) {
                    game.trophies = parse_ucp_trophies(&raw);
                }
            } else if lower.ends_with(".trp") && f.size > 0 && f.size <= MAX_TROPHY_BYTES {
                if let Some(raw) = fs.read_file(f) {
                    game.trophies = parse_trp_trophies(&raw, None);
                }
            }
        }
    }

    game.entry_count = Some(game.files.len());
    finalize_common_game_fields(path, info, game);
}

/// 极速流式提取 PlayStation PKG / exFAT 封面 PNG（供缩略图扩展毫秒级出图，跳过全文件读取）
pub fn extract_ps_icon_from_reader<R: Read + Seek>(
    mut reader: R,
    max_size: u32,
) -> Option<Vec<u8>> {
    let mut head = [0u8; 256];
    let n = reader.read(&mut head).ok()?;
    if n < 0x80 {
        return None;
    }
    let magic = &head[0..4];
    let target_px = if max_size > 0 { max_size } else { 256 };

    if magic == FIH_MAGIC || magic == LIH_MAGIC {
        let emb_off = u64_le(&head, if magic == LIH_MAGIC { 0x30 } else { 0x58 });
        reader.seek(SeekFrom::Start(emb_off)).ok()?;
        let mut chdr = [0u8; 0x80];
        reader.read_exact(&mut chdr).ok()?;
        if &chdr[0..4] != CNT_MAGIC {
            return None;
        }
        return extract_cnt_icon(&mut reader, emb_off, &chdr, target_px);
    }
    if magic == CNT_MAGIC {
        let mut chdr = [0u8; 0x80];
        chdr.copy_from_slice(&head[0..0x80]);
        return extract_cnt_icon(&mut reader, 0, &chdr, target_px);
    }
    if magic == PS3_MAGIC {
        let rev = u16_be(&head, 4);
        let item_count = u32_be(&head, 20) as usize;
        let data_off = u64_be(&head, 32);
        let data_size = u64_be(&head, 40);
        let is_retail = rev == 0x8000;
        let mut keymat = [0u8; 16];
        keymat.copy_from_slice(if is_retail { &head[112..128] } else { &head[96..112] });
        if item_count == 0 || item_count > 10_000 || data_off == 0 {
            return None;
        }
        let tab = ps3_decrypt_slice(&mut reader, data_off, is_retail, &keymat, 0, item_count * 32)?;
        for i in 0..item_count {
            let b = &tab[i * 32..(i + 1) * 32];
            let no = u32_be(b, 0) as u64;
            let ns = u32_be(b, 4) as u64;
            let fo = u64_be(b, 8);
            let fs = u64_be(b, 16);
            if ns == 0 || ns > 256 || no + ns > data_size || !(64..=MAX_MEDIA_BYTES).contains(&fs) {
                continue;
            }
            let nm = ps3_decrypt_slice(&mut reader, data_off, is_retail, &keymat, no, ns as usize)
                .map(|raw| String::from_utf8_lossy(&raw).trim_end_matches('\0').to_ascii_uppercase())
                .unwrap_or_default();
            if nm == "ICON0.PNG" || nm.ends_with("/ICON0.PNG") {
                let raw = ps3_decrypt_slice(&mut reader, data_off, is_retail, &keymat, fo, fs as usize)?;
                return normalize_icon_to_png(&raw, target_px);
            }
        }
    }
    if n >= 11 && &head[3..11] == b"EXFAT   " {
        let img_len = reader.seek(SeekFrom::End(0)).ok()?;
        reader.seek(SeekFrom::Start(0)).ok()?;
        let mut fs = ExfatReader::open(&mut reader, img_len)?;
        let root = fs.list_dir(fs.root_clus, 1 << 20, false);
        let mut sys = root.iter().find(|e| e.is_dir && e.name.eq_ignore_ascii_case("sce_sys")).cloned();
        if sys.is_none() {
            for sub in root.iter().filter(|e| e.is_dir).take(4) {
                let ch = fs.list_dir(sub.first_clus, sub.size, sub.no_fat);
                if let Some(f) = ch.into_iter().find(|e| e.is_dir && e.name.eq_ignore_ascii_case("sce_sys")) {
                    sys = Some(f);
                    break;
                }
            }
        }
        if let Some(sd) = sys {
            let files = fs.list_dir(sd.first_clus, sd.size, sd.no_fat);
            if let Some(ic) = files.iter().find(|e| !e.is_dir && e.name.eq_ignore_ascii_case("icon0.png")) {
                if ic.size > 64 && ic.size <= MAX_MEDIA_BYTES {
                    let raw = fs.read_file(ic)?;
                    return normalize_icon_to_png(&raw, target_px);
                }
            }
        }
    }
    None
}

fn extract_cnt_icon<R: Read + Seek>(
    reader: &mut R,
    base: u64,
    chdr: &[u8; 0x80],
    target_px: u32,
) -> Option<Vec<u8>> {
    let entry_count = (u32_be(chdr, 0x10) as usize).min(20_000);
    let entry_table_off = u32_be(chdr, 0x18) as u64;
    let entries = parse_cnt_entries(reader, base, entry_count, entry_table_off);
    let ic = entries.iter().find(|e| {
        e.name.eq_ignore_ascii_case("icon0.png")
            || e.name.to_ascii_lowercase().ends_with("/icon0.png")
            || e.id == 0x1200
    })?;
    if ic.size < 64 || ic.size > MAX_MEDIA_BYTES {
        return None;
    }
    let raw = read_range(reader, ic.abs_off, ic.size)?;
    normalize_icon_to_png(&raw, target_px)
}

fn parse_cnt_entries<R: Read + Seek>(
    reader: &mut R,
    base: u64,
    entry_count: usize,
    entry_table_off: u64,
) -> Vec<CntEntry> {
    if entry_count == 0 {
        return Vec::new();
    }
    let Some(raw) = read_range(reader, base.saturating_add(entry_table_off), (entry_count * 32) as u64) else {
        return Vec::new();
    };
    let mut entries = Vec::with_capacity(entry_count);
    for i in 0..entry_count {
        if (i + 1) * 32 > raw.len() {
            break;
        }
        let b = &raw[i * 32..(i + 1) * 32];
        let id = u32_be(b, 0);
        let name_off = u32_be(b, 4);
        let off = u32_be(b, 16) as u64;
        let size = u32_be(b, 20) as u64;
        entries.push(CntEntry {
            id,
            name_off,
            size,
            name: String::new(),
            abs_off: base.saturating_add(off),
        });
    }

    // 读取 ID=0x200 的名称表
    let name_table = entries
        .iter()
        .find(|e| e.id == 0x200 && e.size > 0 && e.size <= 4 * 1024 * 1024)
        .and_then(|nt| read_range(reader, nt.abs_off, nt.size))
        .unwrap_or_default();

    for e in &mut entries {
        if e.id == 0x0200 {
            e.name = "entry_names".to_string();
            continue;
        }
        let off = e.name_off as usize;
        let mut nm = if off < name_table.len() {
            let end = name_table[off..]
                .iter()
                .position(|&c| c == 0)
                .map(|p| off + p)
                .unwrap_or(name_table.len());
            String::from_utf8_lossy(&name_table[off..end]).into_owned()
        } else {
            String::new()
        };
        if nm.is_empty() {
            nm = match e.id {
                0x0001 => "digests",
                0x0010 => "entry_keys",
                0x0020 => "image_key",
                0x0080 => "general_digests",
                0x0100 => "metas",
                0x0400 => "license.dat",
                0x0401 => "license.info",
                0x0402 => "nptitle.dat",
                0x0404 => "selfinfo.dat",
                0x0406 => "imageinfo.dat",
                0x0407 => "targetdeltapatch.dat",
                0x0408 => "origin_deltapatch.dat",
                0x0409 => "psreserved.dat",
                0x040a => "pfs_image_digest.dat",
                0x1000 => "param.sfo",
                0x1001 => "playgo-chunk.dat",
                0x1006 => "pic1.png",
                0x100c => "shareoverlayimage.png",
                0x1200 => "icon0.png",
                0x1220 => "pic0.png",
                0x1240 => "pic1.png",
                0x1280 => "icon0.dds",
                0x12a0 => "pic0.dds",
                0x12c0 => "pic1.dds",
                0x2000 => "param.json",
                0x2040 => "pic2.png",
                0x2060 => "pic2.dds",
                _ => "",
            }
            .to_string();
        }
        e.name = nm;
    }
    entries
}

/// 解析 PlayStation 二进制 `param.sfo`（`\x00PSF`）
pub fn parse_sfo(data: &[u8]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if data.len() < 20 || &data[0..4] != b"\x00PSF" {
        return out;
    }
    let key_off = u32_le(data, 8) as usize;
    let data_off = u32_le(data, 12) as usize;
    let count = (u32_le(data, 16) as usize).min(2048);

    for i in 0..count {
        let eo = 20 + i * 16;
        if eo + 16 > data.len() {
            break;
        }
        let key_rel = u16_le(data, eo) as usize;
        let fmt = u16_le(data, eo + 2);
        let dlen = u32_le(data, eo + 4) as usize;
        let dmax = u32_le(data, eo + 8) as usize;
        let doff = u32_le(data, eo + 12) as usize;

        let ks = key_off.saturating_add(key_rel);
        if ks >= data.len() {
            continue;
        }
        let ke = data[ks..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| ks + p)
            .unwrap_or(data.len());
        let key = String::from_utf8_lossy(&data[ks..ke]).into_owned();
        if key.is_empty() {
            continue;
        }

        let vs = data_off.saturating_add(doff);
        if vs >= data.len() {
            continue;
        }
        let val = match fmt {
            0x0204 => {
                let bound = vs.saturating_add(dmax.max(dlen)).min(data.len());
                let ve = data[vs..bound]
                    .iter()
                    .position(|&b| b == 0)
                    .map(|p| vs + p)
                    .unwrap_or(vs.saturating_add(dlen).min(data.len()));
                String::from_utf8_lossy(&data[vs..ve]).trim().to_string()
            }
            0x0404 => {
                if vs + 4 <= data.len() {
                    format!("{:#010x}", u32_le(data, vs))
                } else {
                    String::new()
                }
            }
            _ => {
                let ve = vs.saturating_add(dlen.min(64)).min(data.len());
                data[vs..ve]
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        };
        out.insert(key, val);
    }
    out
}

/// 供其他格式解析器复用：应用 param.json 与 param.sfo 到 PackageInfo / GamePackageInfo
pub(crate) fn apply_param_json_pub(
    val: &serde_json::Value,
    hdr_cid: &str,
    info: &mut PackageInfo,
    game: &mut GamePackageInfo,
) {
    apply_param_json(val, hdr_cid, info, game);
}

/// 对外暴露的二进制 PARAM.SFO 映射函数（供光盘与目录解析复用）
pub(crate) fn apply_param_sfo_pub(
    sfo: &BTreeMap<String, String>,
    hdr_cid: &str,
    path: &Path,
    info: &mut PackageInfo,
    game: &mut GamePackageInfo,
) {
    apply_param_sfo(sfo, hdr_cid, path, info, game);
}

/// 对外暴露的 exFAT 封面快速提取函数（供 .ffpfsc 流复用）
pub(crate) fn extract_exfat_icon_from_reader<R: Read + Seek>(
    reader: &mut R,
    img_len: u64,
    target_px: u32,
) -> Option<Vec<u8>> {
    let mut fs = ExfatReader::open(reader, img_len)?;
    let root = fs.list_dir(fs.root_clus, 1 << 20, false);
    let mut sys = root.iter().find(|e| e.is_dir && e.name.eq_ignore_ascii_case("sce_sys")).cloned();
    if sys.is_none() {
        for sub in root.iter().filter(|e| e.is_dir).take(4) {
            let ch = fs.list_dir(sub.first_clus, sub.size, sub.no_fat);
            if let Some(f) = ch.into_iter().find(|e| e.is_dir && e.name.eq_ignore_ascii_case("sce_sys")) {
                sys = Some(f);
                break;
            }
        }
    }
    if let Some(sd) = sys {
        let files = fs.list_dir(sd.first_clus, sd.size, sd.no_fat);
        if let Some(ic) = files.iter().find(|e| !e.is_dir && e.name.eq_ignore_ascii_case("icon0.png")) {
            if ic.size > 64 && ic.size <= MAX_MEDIA_BYTES {
                let raw = fs.read_file(ic)?;
                return normalize_icon_to_png(&raw, target_px);
            }
        }
    }
    None
}

fn apply_param_sfo(
    sfo: &BTreeMap<String, String>,
    hdr_cid: &str,
    path: &Path,
    info: &mut PackageInfo,
    game: &mut GamePackageInfo,
) {
    if let Some(t) = sfo.get("TITLE").filter(|s| !s.is_empty()) {
        info.app_name = Some(t.replace('\n', " "));
    }
    let cid = sfo
        .get("CONTENT_ID")
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| hdr_cid.to_string());
    if !cid.is_empty() {
        game.content_id = Some(cid.clone());
    }
    let tid = sfo
        .get("TITLE_ID")
        .filter(|s| !s.is_empty())
        .cloned()
        .or_else(|| tid_from_cid(&cid))
        .or_else(|| tid_from_filename(path));
    game.title_id = tid;

    let cat = sfo.get("CATEGORY").map(String::as_str).unwrap_or("");
    let cat_lower = cat.to_ascii_lowercase();
    let cat_label = match cat_lower.as_str() {
        "gd" => "Base Game",
        "gp" => "Update (Patch)",
        "ac" => "DLC / Add-On",
        "hg" | "dg" => "PS3 Game",
        other if !other.is_empty() => other,
        _ => "",
    };
    if !cat_label.is_empty() {
        game.category = Some(cat_label.to_string());
    }

    let ver = if cat.eq_ignore_ascii_case("gp") {
        sfo.get("APP_VER")
            .or_else(|| sfo.get("VERSION"))
            .cloned()
    } else {
        sfo.get("APP_VER")
            .filter(|s| !s.is_empty())
            .or_else(|| sfo.get("VERSION"))
            .cloned()
    };
    if let Some(v) = ver.filter(|s| !s.is_empty()) {
        game.content_version = Some(v.clone());
        info.version_name = Some(v);
    }
    if cat.eq_ignore_ascii_case("gp") {
        if let Some(base_v) = sfo.get("VERSION").filter(|s| !s.is_empty()) {
            game.master_version = Some(base_v.clone());
        }
    }

    if let Some(sys_ver) = sfo.get("SYSTEM_VER").filter(|s| !s.is_empty()) {
        let fw = fmt_fw32(sys_ver);
        if fw != "-" {
            game.required_firmware = Some(fw.clone());
            info.min_os = Some(format!("{} FW {fw}", game.console));
        }
    }

    if let Some(sdk) = extract_ps4_sdk(sfo) {
        game.sdk_version = Some(sdk.clone());
        info.compile_sdk = Some(format!("SDK {sdk}"));
    }

    let lang_cnt = sfo
        .iter()
        .filter(|(k, v)| (k.as_str() == "TITLE" || k.starts_with("TITLE_")) && !v.trim().is_empty())
        .count();
    if lang_cnt > 0 {
        game.language_count = Some(lang_cnt);
    }

    if let Some(pt) = sfo.get("PUBTOOLINFO") {
        if let Some(idx) = pt.find("c_date=") {
            let digits: String = pt[idx + 7..].chars().take(8).collect();
            if digits.len() == 8 && digits.chars().all(|c| c.is_ascii_digit()) {
                game.build_date = Some(format!("{}-{}-{}", &digits[0..4], &digits[4..6], &digits[6..8]));
            }
        }
    }

    for (k, v) in sfo {
        game.raw_params.push(KeyValue {
            key: k.clone(),
            value: v.clone(),
        });
    }
}

fn apply_param_json(
    val: &serde_json::Value,
    hdr_cid: &str,
    info: &mut PackageInfo,
    game: &mut GamePackageInfo,
) {
    if let Some(lp) = val.get("localizedParameters").and_then(|v| v.as_object()) {
        let def_lang = lp
            .get("defaultLanguage")
            .and_then(|v| v.as_str())
            .unwrap_or("en-US");
        let title = lp
            .get(def_lang)
            .and_then(|o| o.get("titleName"))
            .and_then(|v| v.as_str())
            .or_else(|| {
                lp.values()
                    .find_map(|o| o.get("titleName").and_then(|v| v.as_str()))
            });
        if let Some(t) = title.filter(|s| !s.is_empty()) {
            info.app_name = Some(t.to_string());
        }
        let locales: Vec<String> = lp
            .iter()
            .filter(|(k, v)| k.as_str() != "defaultLanguage" && v.get("titleName").is_some())
            .map(|(k, _)| k.clone())
            .collect();
        if !locales.is_empty() {
            game.language_count = Some(locales.len());
            info.supported_locales = locales;
        }
    }

    let cid = val
        .get("contentId")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(hdr_cid);
    if !cid.is_empty() {
        game.content_id = Some(cid.to_string());
    }
    if let Some(tid) = val.get("titleId").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        game.title_id = Some(tid.to_string());
    }
    if let Some(cid_num) = val.get("conceptId") {
        let s = json_scalar_str(cid_num);
        if !s.is_empty() {
            game.concept_id = Some(s);
        }
    }
    if let Some(cv) = val.get("contentVersion").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        game.content_version = Some(cv.to_string());
        info.version_name = Some(cv.to_string());
    }
    if let Some(mv) = val.get("masterVersion").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        game.master_version = Some(mv.to_string());
        info.version_code = Some(mv.to_string());
    }
    if let Some(cat) = val.get("applicationCategoryType").and_then(|v| v.as_u64()) {
        game.category = Some(match cat {
            0 => "Application (APP)".to_string(),
            1 => "Big Application".to_string(),
            2 => "Shell UI".to_string(),
            other => format!("Category {other}"),
        });
    }
    if let Some(drm) = val.get("applicationDrmType").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        let mut chars = drm.chars();
        let cap = match chars.next() {
            Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
            None => String::new(),
        };
        game.drm_type = Some(cap);
    }
    if let Some(req_fw) = val.get("requiredSystemSoftwareVersion") {
        let fw = fmt_ps5_fw(&json_scalar_str(req_fw));
        if fw != "-" {
            game.required_firmware = Some(fw.clone());
            info.min_os = Some(format!("PS5 FW {fw}"));
        }
    }
    if let Some(sdk) = val.get("sdkVersion") {
        let sv = fmt_ps5_fw(&json_scalar_str(sdk));
        if sv != "-" {
            game.sdk_version = Some(sv.clone());
            info.compile_sdk = Some(format!("SDK {sv}"));
        }
    }
    if let Some(cdate) = val
        .get("pubtools")
        .and_then(|v| v.get("creationDate"))
        .and_then(|v| v.as_str())
    {
        let trimmed = cdate.trim();
        if trimmed.len() >= 10 && !trimmed.starts_with("1970-01-01") {
            game.build_date = Some(trimmed[..10].to_string());
        }
    }

    flatten_json_params(val, "", &mut game.raw_params);
}

/// 递归扁平化 JSON 参数树用于 Details 参数明细表展示
fn flatten_json_params(val: &serde_json::Value, prefix: &str, out: &mut Vec<KeyValue>) {
    if out.len() >= 180 {
        return;
    }
    if let serde_json::Value::Object(map) = val {
        for (k, v) in map {
            let key = if prefix.is_empty() {
                k.clone()
            } else {
                format!("{prefix}.{k}")
            };
            match v {
                serde_json::Value::Object(_) => flatten_json_params(v, &key, out),
                serde_json::Value::Array(arr) => {
                    let joined = arr
                        .iter()
                        .take(12)
                        .map(json_scalar_str)
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join(", ");
                    if !joined.is_empty() {
                        out.push(KeyValue { key, value: joined });
                    }
                }
                _ => {
                    let s = json_scalar_str(v);
                    if !s.is_empty() {
                        out.push(KeyValue { key, value: s });
                    }
                }
            }
        }
    }
}

/// 将 JSON 标量值转换为可读字符串
fn json_scalar_str(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

/// 解析 PS5 `trophy00.ucp` 容器条目列表（兼容标准 v1 头部 0x60 偏移表与旧版 0x40 合成表）
fn parse_ucp_entries(data: &[u8]) -> Vec<(String, usize, usize)> {
    let mut files: Vec<(String, usize, usize)> = Vec::new();
    if data.len() < 0x80 || &data[0..4] != UCP_MAGIC {
        return files;
    }

    // 标准 PS5 UCP v1 布局：0x10=entry_count(u32 BE), 0x14=entry_size(0x40), 0x60起每条64B=[32B名 + u64BE偏移 + u64BE大小 + 16B标志]
    let hdr_count = u32_be(data, 0x10) as usize;
    let hdr_esize = u32_be(data, 0x14) as usize;
    if hdr_count > 0 && hdr_count <= 4096 && hdr_esize == 0x40 {
        let table_end = 0x60usize.saturating_add(hdr_count.saturating_mul(hdr_esize));
        if table_end <= data.len() {
            for i in 0..hdr_count {
                let eo = 0x60 + i * hdr_esize;
                let nm = read_c_ascii(&data[eo..eo + 32]);
                let off = u64_be(data, eo + 32) as usize;
                let size = u64_be(data, eo + 40) as usize;
                if !nm.is_empty() && size > 0 && off.saturating_add(size) <= data.len() {
                    files.push((nm, off, size));
                }
            }
            if !files.is_empty() {
                return files;
            }
        }
    }

    // 兼容回退：0x40 起始的 64 字节条目表（u32BE off @ +4, u32BE size @ +12, 32B name @ +32）
    let mut base = 0x40usize;
    while base + 64 <= data.len() && files.len() < 4096 {
        let off = u32_be(data, base + 4) as usize;
        let size = u32_be(data, base + 12) as usize;
        let name_slice = &data[base + 32..base + 64];
        let end = name_slice.iter().position(|&b| b == 0).unwrap_or(32);
        if end == 0 {
            break;
        }
        let Ok(name) = std::str::from_utf8(&name_slice[..end]) else {
            break;
        };
        if size > 0 && off.saturating_add(size) <= data.len() {
            files.push((name.to_string(), off, size));
        } else if size != 0 {
            break;
        }
        base += 64;
    }
    files
}

/// 标准化奖杯 ID 为 4 位数字串（如 "0" / "000" -> "0000"）
fn norm_trophy_id(raw: &str, fallback_idx: usize) -> (usize, String) {
    let n = raw.trim().parse::<usize>().unwrap_or(fallback_idx);
    (n, format!("{n:04}"))
}

/// 解析 PS5 `trophy00.ucp` 明文奖杯容器（联合解析 `tropconf.json` + 多语言 `tropmeta_<lang>.json` + 图标与分组封面）
pub fn parse_ucp_trophies(data: &[u8]) -> Option<TrophySummary> {
    let files = parse_ucp_entries(data);
    if files.is_empty() {
        return None;
    }

    // 1. 提取全部奖杯图标（128px 高清预览）与组封面 icon0_*.png / gr0001_*.png
    let mut icon_map: HashMap<String, String> = HashMap::new();
    let mut group_icon_b64: Option<String> = None;
    let mut fallback_group_icon_b64: Option<String> = None;
    let mut meta_langs: Vec<(String, usize, usize)> = Vec::new();
    let mut tropconf_slice: Option<&[u8]> = None;

    for (nm, off, sz) in &files {
        let lower = nm.to_ascii_lowercase();
        if lower.ends_with(".png") && *sz > 32 && *sz <= 4 * 1024 * 1024 {
            let slice = &data[*off..*off + *sz];
            if lower.starts_with("icon0") && group_icon_b64.is_none() {
                if let Some(norm) = normalize_icon_to_png(slice, 192) {
                    group_icon_b64 = Some(base64::engine::general_purpose::STANDARD.encode(&norm));
                }
            } else if lower.starts_with("gr") && fallback_group_icon_b64.is_none() {
                if let Some(norm) = normalize_icon_to_png(slice, 192) {
                    fallback_group_icon_b64 =
                        Some(base64::engine::general_purpose::STANDARD.encode(&norm));
                }
            } else if let Some(norm) = normalize_icon_to_png(slice, 96) {
                icon_map.insert(lower, base64::engine::general_purpose::STANDARD.encode(&norm));
            }
        } else if lower == "tropconf.json" {
            tropconf_slice = Some(&data[*off..*off + *sz]);
        } else if lower.starts_with("tropmeta_") && lower.ends_with(".json") {
            let lang_tag = &nm[9..nm.len() - 5];
            meta_langs.push((lang_tag.to_string(), *off, *sz));
        }
    }
    meta_langs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut summary = TrophySummary {
        np_comm_id: find_npwr_id(data),
        format: Some("UCP".to_string()),
        group_icon_base64: group_icon_b64.or(fallback_group_icon_b64),
        languages: meta_langs.iter().map(|(l, _, _)| l.clone()).collect(),
        ..Default::default()
    };

    // 2. 解析 tropconf.json（获取精确等级 P/G/S/B、隐藏属性、DLC 分组与 NPWR ID）
    struct ConfEntry {
        id_num: usize,
        id_str: String,
        grade: String,
        hidden: bool,
        group_id: String,
    }
    let mut conf_entries: Vec<ConfEntry> = Vec::new();
    let mut default_lang = String::from("en-US");
    if let Some(raw_conf) = tropconf_slice {
        if let Ok(conf_val) = serde_json::from_slice::<serde_json::Value>(raw_conf) {
            if let Some(np) = conf_val
                .get("trophyNpCommId")
                .or_else(|| conf_val.get("udsNpCommId"))
                .or_else(|| conf_val.get("npCommunicationId"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                summary.np_comm_id = Some(np.to_string());
            }
            if let Some(dl) = conf_val.get("defaultLanguage").and_then(|v| v.as_str()) {
                default_lang = dl.to_string();
            }
            if let Some(arr) = conf_val.get("trophies").and_then(|v| v.as_array()) {
                for (idx, item) in arr.iter().enumerate() {
                    let raw_id = item
                        .get("id")
                        .or_else(|| item.get("trophyId"))
                        .map(json_scalar_str)
                        .unwrap_or_default();
                    let (id_num, id_str) = norm_trophy_id(&raw_id, idx);
                    let raw_grade = item
                        .get("grade")
                        .or_else(|| item.get("trophyGrade"))
                        .or_else(|| item.get("trophyType"))
                        .map(json_scalar_str)
                        .unwrap_or_default();
                    let hidden = item
                        .get("hidden")
                        .or_else(|| item.get("trophyHidden"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let gid = item
                        .get("groupId")
                        .map(json_scalar_str)
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "0000".to_string());
                    conf_entries.push(ConfEntry {
                        id_num,
                        id_str,
                        grade: normalize_trophy_grade(&raw_grade),
                        hidden,
                        group_id: gid,
                    });
                }
            }
        }
    }

    // 3. 选择优先本地化语言 tropmeta_<lang>.json（简体中文 -> 繁体中文 -> 英文 -> 默认语言 -> 首项）
    let picked_meta = meta_langs
        .iter()
        .find(|(l, _, _)| l.eq_ignore_ascii_case("zh-hans") || l.eq_ignore_ascii_case("zh-cn"))
        .or_else(|| {
            meta_langs
                .iter()
                .find(|(l, _, _)| l.eq_ignore_ascii_case("zh-hant") || l.eq_ignore_ascii_case("zh-tw"))
        })
        .or_else(|| meta_langs.iter().find(|(l, _, _)| l.eq_ignore_ascii_case(&default_lang)))
        .or_else(|| meta_langs.iter().find(|(l, _, _)| l.eq_ignore_ascii_case("en-us")))
        .or_else(|| meta_langs.first());

    let mut group_names: HashMap<String, String> = HashMap::new();
    let mut meta_by_id: HashMap<String, (String, Option<String>)> = HashMap::new();
    let mut flat_items_parsed = false;

    if let Some((lang_tag, off, sz)) = picked_meta {
        summary.selected_language = Some(lang_tag.clone());
        let slice = &data[*off..*off + *sz];
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(slice) {
            if summary.np_comm_id.is_none() {
                if let Some(np) = val
                    .get("trophyNpCommId")
                    .or_else(|| val.get("npCommunicationId"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    summary.np_comm_id = Some(np.to_string());
                }
            }
            if let Some(md) = val.get("metadata") {
                if let Some(title) = md
                    .get("titleMetadata")
                    .and_then(|t| t.get("name"))
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    group_names.insert("0000".to_string(), title.to_string());
                    summary.groups.push(KeyValue {
                        key: "0000".to_string(),
                        value: title.to_string(),
                    });
                }
                if let Some(garr) = md.get("groupMetadata").and_then(|v| v.as_array()) {
                    for g in garr {
                        let gid = g.get("id").map(json_scalar_str).unwrap_or_default();
                        let gname = g
                            .get("name")
                            .and_then(|v| v.as_str())
                            .map(str::trim)
                            .unwrap_or("")
                            .to_string();
                        if !gid.is_empty() && !gname.is_empty() {
                            group_names.insert(gid.clone(), gname.clone());
                            summary.groups.push(KeyValue {
                                key: gid,
                                value: gname,
                            });
                        }
                    }
                }
                if let Some(tarr) = md.get("trophyMetadata").and_then(|v| v.as_array()) {
                    for (idx, item) in tarr.iter().enumerate() {
                        let raw_id = item.get("id").map(json_scalar_str).unwrap_or_default();
                        let (_, id_str) = norm_trophy_id(&raw_id, idx);
                        let name = item
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        let detail = item
                            .get("detail")
                            .and_then(|v| v.as_str())
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        meta_by_id.insert(id_str, (name, detail));
                    }
                }
            }

            // 兼容扁平 JSON 结构（如单文件 trophies / trophyList）
            if conf_entries.is_empty() && meta_by_id.is_empty() {
                let arr = val
                    .get("trophies")
                    .and_then(|v| v.as_array())
                    .or_else(|| val.get("trophyList").and_then(|v| v.as_array()));
                if let Some(list) = arr {
                    flat_items_parsed = true;
                    for (idx, item) in list.iter().enumerate() {
                        let raw_id = item
                            .get("trophyId")
                            .or_else(|| item.get("id"))
                            .map(json_scalar_str)
                            .unwrap_or_default();
                        let (id_num, id_str) = norm_trophy_id(&raw_id, idx);
                        let raw_grade = item
                            .get("trophyGrade")
                            .or_else(|| item.get("trophyType"))
                            .or_else(|| item.get("grade"))
                            .map(json_scalar_str)
                            .unwrap_or_default();
                        let name = item
                            .get("trophyName")
                            .or_else(|| item.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        let detail = item
                            .get("trophyDetail")
                            .or_else(|| item.get("detail"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        let hidden = item
                            .get("trophyHidden")
                            .or_else(|| item.get("hidden"))
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        let icon = icon_map
                            .get(&format!("trop{id_num:04}.png"))
                            .or_else(|| icon_map.get(&format!("trop{id_num:03}.png")))
                            .cloned();
                        push_trophy_item(
                            &mut summary,
                            TrophyItem {
                                id: id_str,
                                grade: normalize_trophy_grade(&raw_grade),
                                name: if name.is_empty() {
                                    format!("Trophy #{id_num:04}")
                                } else {
                                    name
                                },
                                detail,
                                hidden,
                                icon_base64: icon,
                                group_id: None,
                                group_name: None,
                            },
                        );
                    }
                }
            }
        }
    }

    // 4. 合并 tropconf + tropmeta 生成完整奖杯条目
    if !flat_items_parsed && !conf_entries.is_empty() {
        for ce in conf_entries {
            let (name, detail) = meta_by_id
                .get(&ce.id_str)
                .cloned()
                .unwrap_or_else(|| (format!("Trophy #{}", ce.id_str), None));
            let icon = icon_map
                .get(&format!("trop{:04}.png", ce.id_num))
                .or_else(|| icon_map.get(&format!("trop{:03}.png", ce.id_num)))
                .cloned();
            let gname = group_names.get(&ce.group_id).cloned();
            push_trophy_item(
                &mut summary,
                TrophyItem {
                    id: ce.id_str,
                    grade: ce.grade,
                    name: if name.is_empty() {
                        format!("Trophy #{:04}", ce.id_num)
                    } else {
                        name
                    },
                    detail,
                    hidden: ce.hidden,
                    icon_base64: icon,
                    group_id: Some(ce.group_id),
                    group_name: gname,
                },
            );
        }
    } else if !flat_items_parsed && !meta_by_id.is_empty() {
        let mut keys: Vec<String> = meta_by_id.keys().cloned().collect();
        keys.sort();
        for id_str in keys {
            if let Some((name, detail)) = meta_by_id.remove(&id_str) {
                let id_num: usize = id_str.parse().unwrap_or(summary.total);
                let icon = icon_map
                    .get(&format!("trop{id_num:04}.png"))
                    .or_else(|| icon_map.get(&format!("trop{id_num:03}.png")))
                    .cloned();
                push_trophy_item(
                    &mut summary,
                    TrophyItem {
                        id: id_str,
                        grade: if id_num == 0 {
                            "Platinum".to_string()
                        } else {
                            "Bronze".to_string()
                        },
                        name,
                        detail,
                        hidden: false,
                        icon_base64: icon,
                        group_id: None,
                        group_name: None,
                    },
                );
            }
        }
    } else if !flat_items_parsed {
        if let Some((_, off, sz)) = files
            .iter()
            .find(|(n, _, _)| n.to_ascii_lowercase().ends_with(".sfm"))
        {
            if let Ok(xml) = std::str::from_utf8(&data[*off..*off + *sz]) {
                parse_trophy_sfm_xml(xml, &icon_map, &mut summary);
            }
        }
    }

    if summary.total > 0 {
        Some(summary)
    } else {
        None
    }
}

/// 解析 PS4/PS5 `trophy00.trp`（支持明文 `TROP.SFM` 及用 NPWR ID 解密 `TROP.ESFM`）
pub fn parse_trp_trophies(data: &[u8], np_hint: Option<&str>) -> Option<TrophySummary> {
    if data.len() < 0x38 || &data[0..4] != TRP_MAGIC {
        return None;
    }
    let count = u32_be(data, 4) as usize;
    let total = u64_be(data, 8) as usize;
    let esize = u32_be(data, 0x14) as usize;
    if count == 0 || count > 10_000 || esize != 0x40 || total > data.len() {
        return None;
    }

    let mut entries: Vec<(String, usize, usize)> = Vec::new();
    for i in 0..count {
        let eo = 0x38 + i * esize;
        if eo + esize > data.len() {
            break;
        }
        let off = u64_be(data, eo + 8) as usize;
        let sz = u64_be(data, eo + 16) as usize;
        let nm = read_c_ascii(&data[eo + 40..eo + 64]);
        if !nm.is_empty() && off.saturating_add(sz) <= data.len() {
            entries.push((nm, off, sz));
        }
    }

    let mut icon_map: HashMap<String, String> = HashMap::new();
    let mut group_icon_b64: Option<String> = None;
    for (nm, off, sz) in &entries {
        let lower = nm.to_ascii_lowercase();
        if lower.ends_with(".png") && *sz > 32 && *sz <= 4 * 1024 * 1024 {
            let slice = &data[*off..*off + *sz];
            if lower.starts_with("icon0") && group_icon_b64.is_none() {
                if let Some(norm) = normalize_icon_to_png(slice, 256) {
                    group_icon_b64 = Some(base64::engine::general_purpose::STANDARD.encode(&norm));
                }
            } else if let Some(norm) = normalize_icon_to_png(slice, 128) {
                icon_map.insert(lower, base64::engine::general_purpose::STANDARD.encode(&norm));
            }
        }
    }

    // 2. 若条目表未列出 PNG，按魔数从 TRP 数据中雕刻内嵌奖杯图标（240x240 等正方形优先）
    if icon_map.is_empty() {
        let carved = carve_trp_icons(data);
        let mut trophy_idx = 0usize;
        for (off, sz, w, h) in carved {
            if w == h && (64..=512).contains(&w) && trophy_idx < 200 {
                if let Some(norm) = normalize_icon_to_png(&data[off..off + sz], 128) {
                    icon_map.insert(
                        format!("trop{trophy_idx:03}.png"),
                        base64::engine::general_purpose::STANDARD.encode(&norm),
                    );
                    trophy_idx += 1;
                }
            }
        }
    }

    let mut summary = TrophySummary {
        np_comm_id: np_hint.map(str::to_string).or_else(|| find_npwr_id(data)),
        format: Some("TRP".to_string()),
        group_icon_base64: group_icon_b64,
        ..Default::default()
    };

    // 1. 尝试明文 TROP.SFM
    if let Some((_, off, sz)) = entries
        .iter()
        .find(|(n, _, _)| n.eq_ignore_ascii_case("TROP.SFM"))
    {
        if let Ok(xml) = std::str::from_utf8(&data[*off..*off + *sz]) {
            parse_trophy_sfm_xml(xml, &icon_map, &mut summary);
        }
    }

    // 2. 若加密（TROP.ESFM），优先用已知 NPWR 解密；若未知或解密失败，纯 Rust 极速探测 NPWR00000_00..NPWR99999_00
    if summary.total == 0 {
        if let Some((_, off, sz)) = entries
            .iter()
            .find(|(n, _, _)| n.eq_ignore_ascii_case("TROP.ESFM"))
        {
            let blob = &data[*off..*off + *sz];
            if let Some(npid) = summary.np_comm_id.clone() {
                if let Some(xml_bytes) = decrypt_trp_esfm(blob, &npid) {
                    if let Ok(xml) = std::str::from_utf8(&xml_bytes) {
                        parse_trophy_sfm_xml(xml, &icon_map, &mut summary);
                    }
                }
            }
            if summary.total == 0 {
                if let Some((found_npid, xml_bytes)) = bruteforce_trp_npwr(blob) {
                    summary.np_comm_id = Some(found_npid);
                    if let Ok(xml) = std::str::from_utf8(&xml_bytes) {
                        parse_trophy_sfm_xml(xml, &icon_map, &mut summary);
                    }
                }
            }
        }
    }

    if summary.total > 0 {
        Some(summary)
    } else {
        None
    }
}

/// 当 TRP 缺失明文 NPWR 时，纯 Rust 无堆分配极速探测 `NPWR00000_00..NPWR99999_00`（单核约 25ms）
fn bruteforce_trp_npwr(blob: &[u8]) -> Option<(String, Vec<u8>)> {
    if blob.len() < 32 || !blob.len().is_multiple_of(16) {
        return None;
    }
    let iv: [u8; 16] = blob[0..16].try_into().ok()?;
    let ct0: [u8; 16] = blob[16..32].try_into().ok()?;
    let key_cipher = Aes128::new(&TRP_TROPHY_KEY);
    let mut np_blk = *b"NPWR00000_00\0\0\0\0";

    for n in 0u32..100_000 {
        np_blk[4] = b'0' + ((n / 10000) % 10) as u8;
        np_blk[5] = b'0' + ((n / 1000) % 10) as u8;
        np_blk[6] = b'0' + ((n / 100) % 10) as u8;
        np_blk[7] = b'0' + ((n / 10) % 10) as u8;
        np_blk[8] = b'0' + (n % 10) as u8;

        // ckey = AES_CBC_ENC(TRP_TROPHY_KEY, iv=0, np_blk) 等价于单块 AES_ECB_ENC
        let ckey = key_cipher.encrypt_block(&np_blk);
        let dec0 = Aes128::new(&ckey).decrypt_block(&ct0);
        // 首字节解密后必须为 '<'（XML 起始符）
        if (dec0[0] ^ iv[0]) != b'<' {
            continue;
        }
        let npid = std::str::from_utf8(&np_blk[..12]).ok()?;
        if let Some(xml) = decrypt_trp_esfm(blob, npid) {
            return Some((npid.to_string(), xml));
        }
    }
    None
}

/// 从 TRP 二进制流按 PNG 头尾签名雕刻内嵌奖杯图标与横幅，返回 `(offset, size, width, height)`
fn carve_trp_icons(data: &[u8]) -> Vec<(usize, usize, u32, u32)> {
    const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos + 33 <= data.len() && out.len() < 300 {
        let Some(rel) = data[pos..].windows(8).position(|w| w == PNG_SIG) else {
            break;
        };
        let s = pos + rel;
        pos = s + 8;
        if s + 33 > data.len() || &data[s + 12..s + 16] != b"IHDR" {
            continue;
        }
        let w = u32_be(data, s + 16);
        let h = u32_be(data, s + 20);
        if w == 0 || h == 0 || w > 2048 || h > 2048 {
            continue;
        }
        // 按 PNG chunk 链安全走到 IEND
        let mut p = s + 8;
        let mut found_end = None;
        while p + 12 <= data.len() && p - s < 4 * 1024 * 1024 {
            let clen = u32_be(data, p) as usize;
            let ctype = &data[p + 4..p + 8];
            let next = p.saturating_add(12).saturating_add(clen);
            if next > data.len() {
                break;
            }
            p = next;
            if ctype == b"IEND" {
                found_end = Some(p);
                break;
            }
        }
        if let Some(end) = found_end {
            out.push((s, end - s, w, h));
            pos = end;
        }
    }
    out
}

/// 使用指定 NPWR 通信 ID 派生密钥并解密 TRP 内嵌的 ESFM 奖杯配置
fn decrypt_trp_esfm(blob: &[u8], npcommid: &str) -> Option<Vec<u8>> {
    if blob.len() < 32 || !blob.len().is_multiple_of(16) {
        return None;
    }
    let mut npid = [0u8; 16];
    let raw = npcommid.as_bytes();
    let take = raw.len().min(16);
    npid[..take].copy_from_slice(&raw[..take]);

    let key_cipher = Aes128::new(&TRP_TROPHY_KEY);
    let ckey_vec = key_cipher.encrypt_cbc_nopad(&[0u8; 16], &npid);
    let ckey: [u8; 16] = ckey_vec.try_into().ok()?;

    let iv: [u8; 16] = blob[0..16].try_into().ok()?;
    let content_cipher = Aes128::new(&ckey);
    let mut pt = content_cipher.decrypt_cbc_nopad(&iv, &blob[16..]);
    let pad = *pt.last()? as usize;
    if pad == 0 || pad > 16 || pad > pt.len() {
        return None;
    }
    if !pt[pt.len() - pad..].iter().all(|&b| b as usize == pad) {
        return None;
    }
    pt.truncate(pt.len() - pad);
    let head = String::from_utf8_lossy(&pt[..pt.len().min(200)]).to_ascii_lowercase();
    if !head.contains("trophy") {
        return None;
    }
    Some(pt)
}

fn parse_trophy_sfm_xml(xml: &str, icons: &HashMap<String, String>, summary: &mut TrophySummary) {
    let Ok(doc) = Document::parse(xml) else {
        return;
    };
    if summary.np_comm_id.is_none() {
        if let Some(np) = doc
            .descendants()
            .find(|n| n.has_tag_name("npcommid"))
            .and_then(|n| n.text())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            summary.np_comm_id = Some(np.to_string());
        }
    }
    for node in doc.descendants().filter(|n| n.has_tag_name("trophy")) {
        let id_str = node.attribute("id").unwrap_or("0");
        let id_num: usize = id_str.parse().unwrap_or(summary.total);
        let ttype = node.attribute("ttype").unwrap_or("B");
        let hidden = node
            .attribute("hidden")
            .map(|v| v.eq_ignore_ascii_case("yes") || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let name = node
            .children()
            .find(|c| c.has_tag_name("name"))
            .and_then(|c| c.text())
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let detail = node
            .children()
            .find(|c| c.has_tag_name("detail"))
            .and_then(|c| c.text())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let icon = icons
            .get(&format!("trop{id_num:03}.png"))
            .or_else(|| icons.get(&format!("trop{id_num:04}.png")))
            .cloned();
        push_trophy_item(summary, TrophyItem {
            id: format!("{id_num:04}"),
            grade: normalize_trophy_grade(ttype),
            name: if name.is_empty() { format!("Trophy #{id_num:04}") } else { name },
            detail,
            hidden,
            icon_base64: icon,
            group_id: None,
            group_name: None,
        });
    }
}

fn push_trophy_item(summary: &mut TrophySummary, item: TrophyItem) {
    match item.grade.as_str() {
        "Platinum" => summary.platinum += 1,
        "Gold" => summary.gold += 1,
        "Silver" => summary.silver += 1,
        _ => summary.bronze += 1,
    }
    if item.icon_base64.is_some() {
        summary.icon_count += 1;
    }
    summary.total += 1;
    summary.items.push(item);
}

fn normalize_trophy_grade(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "p" | "platinum" => "Platinum".to_string(),
        "g" | "gold" => "Gold".to_string(),
        "s" | "silver" => "Silver".to_string(),
        _ => "Bronze".to_string(),
    }
}

/// PS3 NPDRM 数据段流式解密（Retail = AES-128-CTR，Debug = SHA1-XOR）
fn ps3_decrypt_slice<R: Read + Seek>(
    reader: &mut R,
    data_off: u64,
    is_retail: bool,
    keymat: &[u8; 16],
    rel_off: u64,
    len: usize,
) -> Option<Vec<u8>> {
    if len == 0 {
        return Some(Vec::new());
    }
    let raw = read_range(reader, data_off.saturating_add(rel_off), len as u64)?;
    if is_retail {
        let aes = Aes128::new(&PS3_RETAIL_KEY);
        Some(aes.apply_ctr(keymat, rel_off, &raw))
    } else {
        // PS3 Debug NPDRM: 64 字节 key 模板：[qa[0..8], qa[0..8], qa[8..16], qa[8..16], 0*24, u64_be(block_idx)]
        let mut key_buf = [0u8; 64];
        key_buf[0..8].copy_from_slice(&keymat[0..8]);
        key_buf[8..16].copy_from_slice(&keymat[0..8]);
        key_buf[16..24].copy_from_slice(&keymat[8..16]);
        key_buf[24..32].copy_from_slice(&keymat[8..16]);

        let mut out = Vec::with_capacity(raw.len());
        let mut blk_idx = rel_off / 16;
        let mut pos_in_blk = (rel_off % 16) as usize;
        let mut rem = raw.as_slice();
        while !rem.is_empty() {
            key_buf[56..64].copy_from_slice(&blk_idx.to_be_bytes());
            let hash = Sha1::digest(key_buf);
            let take = (16 - pos_in_blk).min(rem.len());
            for i in 0..take {
                out.push(rem[i] ^ hash[pos_in_blk + i]);
            }
            rem = &rem[take..];
            blk_idx += 1;
            pos_in_blk = 0;
        }
        Some(out)
    }
}

/// 统一填充 PackageInfo 共享摘要字段与推荐重命名（供所有游戏格式复用）
pub fn finalize_common_game_fields(path: &Path, info: &mut PackageInfo, mut game: GamePackageInfo) {
    if info.package_id.is_none() {
        info.package_id = game.content_id.clone().or_else(|| game.title_id.clone());
    }
    if info.version_name.is_none() {
        info.version_name = game.content_version.clone();
    }
    if info.min_os.is_none() {
        if let Some(fw) = &game.required_firmware {
            info.min_os = Some(format!("{} FW {fw}", game.console));
        }
    }
    if info.app_name.is_none() {
        info.app_name = game
            .title_id
            .clone()
            .or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()));
    }

    // 同步关键徽标到 tech_tags（确保列表/Diff/Markdown 报告也完整展示）
    if let Some(dist) = &game.distribution {
        info.push_tech_tag(dist.clone());
    }
    if let Some(cat) = &game.category {
        info.push_tech_tag(cat.clone());
    }
    if let Some(reg) = &game.region {
        info.push_tech_tag(reg.clone());
    }
    if let Some(tr) = &game.trophies {
        info.push_tech_tag(format!("🏆 {} Trophies", tr.total));
    }

    // 推荐规范文件名（参考 pkg-viewer：Title - TID - vVersion - Region.ext）
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    let suggested = build_suggested_game_filename(
        info.app_name.as_deref().unwrap_or(""),
        game.title_id.as_deref().unwrap_or(""),
        game.content_version
            .as_deref()
            .or(info.version_name.as_deref())
            .unwrap_or(""),
        game.region_short.as_deref().unwrap_or(""),
        &ext,
    );
    if !suggested.is_empty() {
        game.suggested_filename = Some(suggested);
    }

    info.game = Some(game);
}

/// 根据游戏标题、Title ID、版本与区服拼装规范建议文件名
pub fn build_suggested_game_filename(
    title: &str,
    tid: &str,
    version: &str,
    region_short: &str,
    ext: &str,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    let clean_title = sanitize_filename_component(title);
    if !clean_title.is_empty() {
        parts.push(clean_title);
    }
    let clean_tid = sanitize_filename_component(tid);
    if !clean_tid.is_empty() {
        parts.push(clean_tid);
    }
    let clean_ver = version.trim().trim_start_matches('v').trim_start_matches('V');
    if !clean_ver.is_empty() && clean_ver != "-" {
        parts.push(format!("v{}", sanitize_filename_component(clean_ver)));
    }
    let clean_reg = sanitize_filename_component(region_short);
    if !clean_reg.is_empty() && clean_reg != "-" {
        parts.push(clean_reg);
    }
    if parts.is_empty() {
        return String::new();
    }
    format!("{}{ext}", parts.join(" - "))
}

/// 清理文件名片段中的非法路径字符并压缩多余空格
pub fn sanitize_filename_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r' | '\t' => {
                out.push(' ');
            }
            '™' | '®' | '©' => {}
            _ => out.push(ch),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 将原始图片缩放并归一化为 Base64 媒体图集条目（保留原始文件大小元数据；4K/高清不透明背景图使用高质量 JPEG 预览以压缩 10x+ 体积）
pub fn encode_media_image(name: &str, raw: &[u8], max_side: u32) -> Option<GameMediaImage> {
    let img = image::load_from_memory(raw).ok()?;
    let (w, h) = (img.width(), img.height());
    let has_alpha = img.color().has_alpha();
    let use_jpeg = (w > 640 || h > 640) && (!has_alpha || is_opaque_image(&img));
    let norm = if use_jpeg {
        let target = if w > max_side || h > max_side {
            img.thumbnail(max_side, max_side)
        } else {
            img
        };
        let rgb = target.to_rgb8();
        let mut buf = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 86);
        enc.encode_image(&rgb).ok()?;
        buf
    } else if w > max_side || h > max_side {
        let resized = img.thumbnail(max_side, max_side);
        let mut buf = std::io::Cursor::new(Vec::new());
        resized.write_to(&mut buf, image::ImageFormat::Png).ok()?;
        buf.into_inner()
    } else if raw.starts_with(b"\x89PNG\r\n\x1a\n") {
        raw.to_vec()
    } else {
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).ok()?;
        buf.into_inner()
    };
    let raw_len = raw.len() as u64;
    Some(GameMediaImage {
        name: name.to_string(),
        width: w,
        height: h,
        png_base64: base64::engine::general_purpose::STANDARD.encode(&norm),
        size: Some(raw_len),
        size_human: Some(format_bytes(raw_len)),
    })
}

/// 快速采样检查带 Alpha 通道的大图是否完全不透明（用于判断能否用高质量 JPEG 预览节省体积）
fn is_opaque_image(img: &image::DynamicImage) -> bool {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return true;
    }
    let step_x = (w / 16).max(1);
    let step_y = (h / 16).max(1);
    let mut y = 0;
    while y < h {
        let mut x = 0;
        while x < w {
            if rgba.get_pixel(x, y)[3] < 250 {
                return false;
            }
            x += step_x;
        }
        y += step_y;
    }
    true
}

/// 轻量化读取 DDS 头部 148 字节以解析像素格式与分辨率（无需解码 8MB 纹理载荷）
fn inspect_dds_codec<R: Read + Seek>(reader: &mut R, off: u64, size: u64) -> Option<String> {
    if size < 128 {
        return None;
    }
    let want = (size as usize).min(148);
    let hdr = read_range(reader, off, want as u64)?;
    if hdr.len() < 128 || &hdr[0..4] != b"DDS " {
        return None;
    }
    let h = u32_le(&hdr, 12);
    let w = u32_le(&hdr, 16);
    let pf_flags = u32_le(&hdr, 80);
    let fmt = if (pf_flags & 0x4) != 0 {
        let fourcc = &hdr[84..88];
        if fourcc == b"DX10" && hdr.len() >= 132 {
            match u32_le(&hdr, 128) {
                70..=72 => "BC1",
                73..=75 => "BC2",
                76..=78 => "BC3",
                79..=81 => "BC4",
                82..=84 => "BC5",
                94..=96 => "BC6H",
                97..=99 => "BC7",
                28 | 29 => "RGBA8",
                87 | 91 => "BGRA8",
                _ => "DX10",
            }
        } else {
            match fourcc {
                b"DXT1" => "DXT1",
                b"DXT3" => "DXT3",
                b"DXT5" => "DXT5",
                _ => "DDS",
            }
        }
    } else {
        "RGBA"
    };
    if w > 0 && h > 0 && w <= 16384 && h <= 16384 {
        Some(format!("DDS · {fmt} {w}×{h}"))
    } else {
        Some(format!("DDS · {fmt}"))
    }
}

/// 按条目名从 PS4/PS5 PKG 中按需提取原始未压缩字节（支持单文件导出、原图保存与实时预览）
pub fn extract_ps_pkg_entry_bytes(path: &Path, entry_path: &str) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    let mut head = [0u8; 256];
    let n = file.read(&mut head).ok()?;
    if n < 0x80 {
        return None;
    }
    let (base, chdr) = locate_cnt_header(&mut file, &head)?;
    let entry_count = (u32_be(&chdr, 0x10) as usize).min(20_000);
    let entry_table_off = u32_be(&chdr, 0x18) as u64;
    let entries = parse_cnt_entries(&mut file, base, entry_count, entry_table_off);

    let target = entries.iter().find(|e| {
        let disp = if e.name.is_empty() {
            format!("entry_{:#06x}", e.id)
        } else {
            e.name.clone()
        };
        disp.eq_ignore_ascii_case(entry_path)
    })?;
    if target.size == 0 || target.size > MAX_EXTRACT_ENTRY_BYTES {
        return None;
    }
    read_range(&mut file, target.abs_off, target.size)
}

/// 将 PS4/PS5 PKG 内置的全部高清原始奖杯图标（含封面与分组图）导出至目标目录，返回成功写出文件数
pub fn export_ps_pkg_trophy_icons(path: &Path, out_dir: &Path) -> Result<usize, String> {
    let mut file = File::open(path).map_err(|e| format!("无法打开 PKG 文件: {e}"))?;
    let mut head = [0u8; 256];
    let n = file.read(&mut head).map_err(|e| format!("读取 PKG 头部失败: {e}"))?;
    if n < 0x80 {
        return Err("PKG 文件不完整".to_string());
    }
    let (base, chdr) = locate_cnt_header(&mut file, &head)
        .ok_or_else(|| "当前 PKG 不包含明文 CNT 容器".to_string())?;
    let entry_count = (u32_be(&chdr, 0x10) as usize).min(20_000);
    let entry_table_off = u32_be(&chdr, 0x18) as u64;
    let entries = parse_cnt_entries(&mut file, base, entry_count, entry_table_off);

    fs::create_dir_all(out_dir).map_err(|e| format!("创建输出目录失败: {e}"))?;
    let mut exported = 0usize;

    // 优先导出 UCP 中的原始 PNG
    let mut ucp_candidates: Vec<&CntEntry> = entries
        .iter()
        .filter(|e| {
            let l = e.name.to_ascii_lowercase();
            (l.ends_with(".ucp") || e.id == 0x1480)
                && e.size > 0
                && e.size <= MAX_TROPHY_BYTES
        })
        .collect();
    ucp_candidates.sort_by_key(|e| {
        let l = e.name.to_ascii_lowercase();
        if l.contains("trophy") || e.id == 0x1480 { 0u8 } else { 1 }
    });
    for ucp_e in ucp_candidates {
        if let Some(raw) = read_range(&mut file, ucp_e.abs_off, ucp_e.size) {
            for (nm, off, sz) in parse_ucp_entries(&raw) {
                if nm.to_ascii_lowercase().ends_with(".png") && sz > 32 {
                    let safe_name = sanitize_filename_component(
                        Path::new(&nm)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("icon.png"),
                    );
                    if !safe_name.is_empty() && fs::write(out_dir.join(safe_name), &raw[off..off + sz]).is_ok() {
                        exported += 1;
                    }
                }
            }
            if exported > 0 {
                return Ok(exported);
            }
        }
    }

    // 回退导出 TRP 中的原始 PNG（或雕刻 PNG）
    if let Some(trp_e) = entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with(".trp") && e.size > 0 && e.size <= MAX_TROPHY_BYTES)
    {
        if let Some(raw) = read_range(&mut file, trp_e.abs_off, trp_e.size) {
            if raw.len() >= 0x38 && &raw[0..4] == TRP_MAGIC {
                let count = (u32_be(&raw, 4) as usize).min(10_000);
                let esize = u32_be(&raw, 0x14) as usize;
                if esize == 0x40 {
                    for i in 0..count {
                        let eo = 0x38 + i * esize;
                        if eo + esize > raw.len() {
                            break;
                        }
                        let off = u64_be(&raw, eo + 8) as usize;
                        let sz = u64_be(&raw, eo + 16) as usize;
                        let nm = read_c_ascii(&raw[eo + 40..eo + 64]);
                        if nm.to_ascii_lowercase().ends_with(".png")
                            && sz > 32
                            && off.saturating_add(sz) <= raw.len()
                        {
                            let safe_name = sanitize_filename_component(&nm);
                            if !safe_name.is_empty()
                                && fs::write(out_dir.join(safe_name), &raw[off..off + sz]).is_ok()
                            {
                                exported += 1;
                            }
                        }
                    }
                }
                if exported == 0 {
                    for (idx, (off, sz, _, _)) in carve_trp_icons(&raw).into_iter().enumerate() {
                        if fs::write(out_dir.join(format!("trop{idx:04}.png")), &raw[off..off + sz]).is_ok() {
                            exported += 1;
                        }
                    }
                }
            }
        }
    }

    Ok(exported)
}

/// 定位 PS4/PS5 PKG 内的 CNT 头部基址与 0x80 字节头内容
fn locate_cnt_header<R: Read + Seek>(reader: &mut R, head: &[u8]) -> Option<(u64, [u8; 0x80])> {
    if head.len() < 0x80 {
        return None;
    }
    let magic = &head[0..4];
    if magic == FIH_MAGIC || magic == LIH_MAGIC {
        let emb_off = u64_le(head, if magic == LIH_MAGIC { 0x30 } else { 0x58 });
        reader.seek(SeekFrom::Start(emb_off)).ok()?;
        let mut chdr = [0u8; 0x80];
        reader.read_exact(&mut chdr).ok()?;
        if &chdr[0..4] == CNT_MAGIC {
            return Some((emb_off, chdr));
        }
        return None;
    }
    if magic == CNT_MAGIC {
        let mut chdr = [0u8; 0x80];
        chdr.copy_from_slice(&head[0..0x80]);
        return Some((0, chdr));
    }
    None
}

/// 按分类聚合字节数并生成包体积构成可视化分片列表
pub fn finalize_size_breakdown(
    acc: BTreeMap<&'static str, (&'static str, u64)>,
    total: u64,
) -> Vec<SizeSegment> {
    let mut segs: Vec<SizeSegment> = acc
        .into_iter()
        .filter(|(_, (_, b))| *b > 0)
        .map(|(k, (l, b))| SizeSegment {
            key: k.to_string(),
            label: l.to_string(),
            bytes: b,
            bytes_human: format_bytes(b),
            percent: (b as f64 * 100.0 / total as f64) as f32,
        })
        .collect();
    // 按体积从大到小排序各构成段
    segs.sort_by_key(|s| std::cmp::Reverse(s.bytes));
    segs
}

fn infer_entry_codec(lower: &str) -> Option<String> {
    if lower.ends_with(".png") {
        Some("PNG".to_string())
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Some("JPEG".to_string())
    } else if lower.ends_with(".dds") {
        Some("DDS".to_string())
    } else if lower.ends_with(".json") {
        Some("JSON".to_string())
    } else if lower.ends_with(".sfo") {
        Some("SFO".to_string())
    } else if lower.ends_with(".trp") {
        Some("TRP".to_string())
    } else if lower.ends_with(".ucp") {
        Some("UCP".to_string())
    } else if lower.ends_with(".at9") {
        Some("ATRAC9".to_string())
    } else if lower.ends_with(".at3") {
        Some("ATRAC3".to_string())
    } else if lower.ends_with(".xml") {
        Some("XML".to_string())
    } else if lower.ends_with(".dat") || lower.ends_with(".info") {
        Some("System".to_string())
    } else {
        None
    }
}

fn find_npwr_id(data: &[u8]) -> Option<String> {
    let needle = b"NPWR";
    let mut pos = 0;
    while pos + 12 <= data.len() {
        let Some(rel) = data[pos..].windows(4).position(|w| w == needle) else {
            break;
        };
        let s = pos + rel;
        if s + 12 <= data.len()
            && data[s + 4..s + 9].iter().all(|b| b.is_ascii_digit())
            && data[s + 9] == b'_'
            && data[s + 10..s + 12].iter().all(|b| b.is_ascii_digit())
        {
            return Some(String::from_utf8_lossy(&data[s..s + 12]).into_owned());
        }
        pos = s + 1;
    }
    None
}

fn extract_ps4_sdk(sfo: &BTreeMap<String, String>) -> Option<String> {
    for k in ["SDK_VER", "SDK_VERSION"] {
        if let Some(v) = sfo.get(k) {
            let f = fmt_fw32(v);
            if f != "-" {
                return Some(f);
            }
        }
    }
    if let Some(pt) = sfo.get("PUBTOOLINFO") {
        if let Some(idx) = pt.find("sdk_ver=") {
            let hex_s: String = pt[idx + 8..]
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            if let Ok(n) = u32::from_str_radix(&hex_s, 16) {
                let f = fmt_fw32(&format!("{n:#010x}"));
                if f != "-" {
                    return Some(f);
                }
            }
        }
    }
    None
}

pub fn fmt_fw32(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() || s == "-" {
        return "-".to_string();
    }
    let parsed = if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).ok()
    } else if s.chars().all(|c| c.is_ascii_digit()) {
        s.parse::<u32>().ok()
    } else {
        return s.to_string();
    };
    let Some(n) = parsed else {
        return s.to_string();
    };
    if n < 0x0100_0000 {
        return "-".to_string();
    }
    let hi = (n >> 24) & 0xFF;
    let lo = (n >> 16) & 0xFF;
    if (hi >> 4) > 9 || (hi & 0xF) > 9 || (lo >> 4) > 9 || (lo & 0xF) > 9 {
        return s.to_string();
    }
    let major = format!("{hi:02X}");
    let major_trim = major.trim_start_matches('0');
    let major_final = if major_trim.is_empty() { "0" } else { major_trim };
    format!("{major_final}.{lo:02X}")
}

fn fmt_ps5_fw(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() || s == "-" {
        return "-".to_string();
    }
    let parsed = if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()
    } else if s.chars().all(|c| c.is_ascii_digit()) {
        s.parse::<u64>().ok()
    } else {
        return s.to_string();
    };
    let Some(n) = parsed else {
        return s.to_string();
    };
    let top = (n >> 48) & 0xFFFF;
    if top == 0 {
        return fmt_fw32(&format!("{n:#010x}"));
    }
    format!("{:X}.{:02X}", (top >> 8) & 0xFF, top & 0xFF)
}

pub fn region_from_cid(cid: &str) -> (&'static str, &'static str) {
    let pre = cid.split('-').next().unwrap_or("");
    let two: String = pre.chars().take(2).collect::<String>().to_ascii_uppercase();
    match two.as_str() {
        "EP" => ("Europe", "EU"),
        "UP" => ("Americas", "US"),
        "JP" => ("Japan", "JP"),
        "HP" => ("Asia", "AS"),
        "KP" => ("Korea", "KR"),
        _ => ("", ""),
    }
}

fn ps3_tid_region(tid: &str) -> Option<(&'static str, &'static str)> {
    let up = tid.to_ascii_uppercase();
    if up.len() < 4 {
        return None;
    }
    match &up[2..4] {
        "US" | "UA" => Some(("Americas", "US")),
        "ES" | "EA" => Some(("Europe", "EU")),
        "JS" | "JM" => Some(("Japan", "JP")),
        "AS" => Some(("Asia", "AS")),
        _ => None,
    }
}

fn tid_from_cid(cid: &str) -> Option<String> {
    let mid = cid.split('-').nth(1)?;
    let tid = mid.split('_').next()?.trim().to_ascii_uppercase();
    if tid.len() >= 9 {
        Some(tid)
    } else {
        None
    }
}

fn tid_from_filename(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?.to_ascii_uppercase();
    for prefix in ["PPSA", "CUSA", "NPUB", "NPEB", "NPJB", "BLUS", "BLES", "BCUS", "BCES", "PCSE", "PCSB", "PCSG"] {
        if let Some(i) = name.find(prefix) {
            let cand: String = name[i..].chars().take(9).collect();
            if cand.len() == 9 && cand[4..].chars().all(|c| c.is_ascii_digit()) {
                return Some(cand);
            }
        }
    }
    None
}

fn extract_cid_from_name(name: &str) -> Option<String> {
    let up = name.to_ascii_uppercase();
    for pre in ["EP", "UP", "JP", "HP", "KP"] {
        let mut search = 0;
        while let Some(rel) = up[search..].find(pre) {
            let start = search + rel;
            let rest = &up[start..];
            if rest.len() >= 36 && rest.as_bytes()[6] == b'-' && rest.as_bytes()[16] == b'_' {
                let cid: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if cid.len() >= 20 {
                    return Some(cid);
                }
            }
            search = start + 2;
        }
    }
    None
}

fn split_pkg_stem(fname: &str) -> Option<(String, u32)> {
    let lower = fname.to_ascii_lowercase();
    let stem = lower.strip_suffix(".pkg")?;
    let (prefix, num_s) = stem.rsplit_once('_')?;
    if !num_s.is_empty() && num_s.chars().all(|c| c.is_ascii_digit()) {
        let idx = num_s.parse::<u32>().ok()?;
        Some((prefix.to_string(), idx))
    } else {
        None
    }
}

fn read_range<R: Read + Seek>(reader: &mut R, off: u64, len: u64) -> Option<Vec<u8>> {
    if len == 0 || len > 64 * 1024 * 1024 {
        return None;
    }
    reader.seek(SeekFrom::Start(off)).ok()?;
    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf).ok()?;
    Some(buf)
}

fn read_c_ascii(slice: &[u8]) -> String {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).trim().to_string()
}

fn u16_be(b: &[u8], o: usize) -> u16 {
    u16::from_be_bytes([b[o], b[o + 1]])
}
fn u16_le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32_be(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn u32_le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn u64_be(b: &[u8], o: usize) -> u64 {
    u64::from_be_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]))
}
fn u64_le(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]))
}

// ---------- 纯 Rust 只读 exFAT 遍历器（用于 PS5 .exfat 镜像）----------

#[derive(Clone)]
struct ExfatItem {
    name: String,
    is_dir: bool,
    first_clus: u32,
    size: u64,
    no_fat: bool,
}

struct ExfatReader<'a, R: Read + Seek> {
    r: &'a mut R,
    img_size: u64,
    bps: u64,
    spc: u64,
    clus_bytes: u64,
    fat_sec: u64,
    data_sec: u64,
    root_clus: u32,
}

impl<'a, R: Read + Seek> ExfatReader<'a, R> {
    fn open(r: &'a mut R, img_size: u64) -> Option<Self> {
        r.seek(SeekFrom::Start(0)).ok()?;
        let mut bs = [0u8; 512];
        r.read_exact(&mut bs).ok()?;
        if &bs[3..11] != b"EXFAT   " || bs[510] != 0x55 || bs[511] != 0xAA {
            return None;
        }
        let bps_shift = bs[108];
        let spc_shift = bs[109];
        if !(9..=12).contains(&bps_shift) || spc_shift > 25 {
            return None;
        }
        let bps = 1u64 << bps_shift;
        let spc = 1u64 << spc_shift;
        let clus_bytes = bps.saturating_mul(spc);
        let fat_sec = u32_le(&bs, 80) as u64;
        let data_sec = u32_le(&bs, 88) as u64;
        let root_clus = u32_le(&bs, 96);
        if root_clus < 2 || clus_bytes == 0 {
            return None;
        }
        Some(Self {
            r,
            img_size,
            bps,
            spc,
            clus_bytes,
            fat_sec,
            data_sec,
            root_clus,
        })
    }

    fn clus_off(&self, clus: u32) -> u64 {
        self.data_sec
            .saturating_add((clus.saturating_sub(2) as u64).saturating_mul(self.spc))
            .saturating_mul(self.bps)
    }

    fn fat_next(&mut self, clus: u32) -> Option<u32> {
        let off = self
            .fat_sec
            .saturating_mul(self.bps)
            .saturating_add((clus as u64).saturating_mul(4));
        if off + 4 > self.img_size {
            return None;
        }
        self.r.seek(SeekFrom::Start(off)).ok()?;
        let mut b = [0u8; 4];
        self.r.read_exact(&mut b).ok()?;
        let v = u32::from_le_bytes(b);
        if v >= 0xFFFF_FFF8 {
            None
        } else {
            Some(v)
        }
    }

    fn read_chain(&mut self, first: u32, size: u64) -> Vec<u8> {
        let cap = size.min(MAX_TROPHY_BYTES) as usize;
        let mut out = Vec::with_capacity(cap.min(1 << 20));
        let mut clus = first;
        let mut steps = 0usize;
        while out.len() < cap && clus >= 2 && steps < 4096 {
            steps += 1;
            let off = self.clus_off(clus);
            if off >= self.img_size {
                break;
            }
            let want = (self.clus_bytes as usize).min(cap - out.len());
            if self.r.seek(SeekFrom::Start(off)).is_err() {
                break;
            }
            let mut chunk = vec![0u8; want];
            if self.r.read_exact(&mut chunk).is_err() {
                break;
            }
            out.extend_from_slice(&chunk);
            match self.fat_next(clus) {
                Some(0) => clus = clus.saturating_add(1),
                Some(nxt) => clus = nxt,
                None => break,
            }
        }
        out
    }

    fn read_file(&mut self, item: &ExfatItem) -> Option<Vec<u8>> {
        if item.size == 0 || item.size > MAX_TROPHY_BYTES {
            return None;
        }
        if item.no_fat {
            let off = self.clus_off(item.first_clus);
            read_range(self.r, off, item.size)
        } else {
            Some(self.read_chain(item.first_clus, item.size))
        }
    }

    fn list_dir(&mut self, first: u32, max_bytes: u64, no_fat: bool) -> Vec<ExfatItem> {
        let eff_max = if max_bytes == 0 {
            self.clus_bytes.max(1 << 20)
        } else {
            max_bytes
        };
        let cap = eff_max.min(4 * 1024 * 1024);
        let raw = if no_fat {
            let off = self.clus_off(first);
            let avail = self.img_size.saturating_sub(off);
            let read_len = cap.min(avail);
            if read_len == 0 {
                Vec::new()
            } else {
                read_range(self.r, off, read_len).unwrap_or_default()
            }
        } else {
            self.read_chain(first, cap)
        };
        let mut items = Vec::new();
        let mut i = 0usize;
        let mut pending: Option<(u16, u8, bool, u32, u64, Vec<u16>)> = None;

        while i + 32 <= raw.len() {
            let etype = raw[i];
            if etype == 0x00 {
                break;
            }
            if etype == 0x85 {
                let nsec = raw[i + 1];
                let attrs = u16_le(&raw, i + 4);
                pending = Some((attrs, nsec, false, 0, 0, Vec::new()));
            } else if etype == 0xC0 {
                if let Some(ref mut p) = pending {
                    let flags = raw[i + 1];
                    p.2 = (flags & 0x02) != 0;
                    p.3 = u32_le(&raw, i + 20);
                    p.4 = u64_le(&raw, i + 24);
                }
            } else if etype == 0xC1 {
                let mut completed = None;
                if let Some(ref mut p) = pending {
                    for k in 0..15 {
                        let ch = u16_le(&raw, i + 2 + k * 2);
                        if ch != 0 {
                            p.5.push(ch);
                        }
                    }
                    let expected_name_entries = p.1.saturating_sub(1) as usize;
                    let cur_name_entries = p.5.len().div_ceil(15);
                    if cur_name_entries >= expected_name_entries.max(1)
                        || (i + 64 <= raw.len() && raw[i + 32] != 0xC1)
                        || i + 64 > raw.len()
                    {
                        let name = String::from_utf16_lossy(&p.5);
                        completed = Some(ExfatItem {
                            name,
                            is_dir: (p.0 & 0x10) != 0,
                            first_clus: p.3,
                            size: p.4,
                            no_fat: p.2,
                        });
                    }
                }
                if let Some(it) = completed {
                    if !it.name.is_empty() {
                        items.push(it);
                    }
                    pending = None;
                }
            }
            i += 32;
        }
        items
    }
}
