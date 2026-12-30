//! 主机光盘镜像与解包游戏目录纯 Rust 离线解析器：
//! - PS5 压缩 PFS 镜像（`.ffpfsc`：纯 Rust 按需块解压 PFSC 虚拟流 + 复用 ExfatReader）
//! - PS2 光盘 `.iso`（ISO9660 只读遍历 → `SYSTEM.CNF` 序列号/版本/制式 + 文件清单）
//! - PS3 光盘 `.iso`（ISO9660 只读遍历 → `PS3_DISC.SFB` + `PS3_GAME/PARAM.SFO` + `ICON0.PNG` / `PIC1.PNG`）
//! - Xbox 360 光盘 `.iso`（XDVDFS `MICROSOFT*XBOX*MEDIA` 二叉目录树 → `default.xex` + `$TitleUpdate`）
//! - 解包游戏目录：PS5 App 文件夹 / PS3 `PS3_GAME` / Wii U NUS (`title.tmd`) / Xbox 360 GOD 目录

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use flate2::read::ZlibDecoder;

use super::game_ps::{
    apply_param_json_pub, apply_param_sfo_pub, encode_media_image, extract_exfat_icon_from_reader,
    finalize_common_game_fields, finalize_size_breakdown, fmt_fw32, inspect_exfat_reader,
    parse_sfo, parse_trp_trophies, parse_ucp_trophies,
};
use super::game_xbox::read_xex2_exec_meta;
use crate::icon::normalize_icon_to_png;
use crate::model::{format_bytes, GameEntryInfo, GamePackageInfo, KeyValue, PackageInfo, PackageKind};

const ISO_SECTOR: u64 = 2048;
const XDVDFS_MAGIC: &[u8; 20] = b"MICROSOFT*XBOX*MEDIA";
const PFSC_MAGIC: &[u8; 4] = b"PFSC";

/// 快速判断 `.iso` 是否为受支持的主机游戏光盘镜像（非游戏 ISO 返回 None，避免劫持系统/普通镜像）
pub fn detect_game_iso_kind(path: &Path) -> Option<PackageKind> {
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 17 * ISO_SECTOR {
        return None;
    }

    // 1. 检查 Xbox 360 XDVDFS（Sector 32 或常见分区偏移）
    if find_xdvdfs_base(&mut f, len).is_some() {
        return Some(PackageKind::Xbox360Iso);
    }

    // 2. 检查 ISO9660 主卷描述符（Sector 16）
    let pvd = read_iso_pvd(&mut f)?;
    let root_entries = list_iso_dir(&mut f, pvd.root_lba, pvd.root_size, len, "", 1);
    let has_ps3 = root_entries.iter().any(|e| {
        let u = e.name.to_ascii_uppercase();
        u == "PS3_DISC.SFB" || u == "PS3_GAME"
    });
    if has_ps3 {
        return Some(PackageKind::Ps3Iso);
    }
    if let Some(cnf) = root_entries
        .iter()
        .find(|e| !e.is_dir && e.name.eq_ignore_ascii_case("SYSTEM.CNF") && e.size > 0 && e.size <= 8192)
    {
        if let Some(raw) = read_exact_at(&mut f, cnf.lba * ISO_SECTOR, cnf.size as usize) {
            let txt = String::from_utf8_lossy(&raw).to_ascii_uppercase();
            if txt.contains("BOOT2") || txt.contains("CDROM0:") {
                return Some(PackageKind::Ps2Iso);
            }
        }
    }
    None
}

/// 快速判断目录是否为受支持的主机游戏解包目录（普通文件夹返回 None）
pub fn detect_game_folder_kind(path: &Path) -> Option<PackageKind> {
    if !path.is_dir() {
        return None;
    }
    // 1. PS5 App Folder: sce_sys/param.json
    if path.join("sce_sys").join("param.json").is_file() {
        return Some(PackageKind::Ps5Folder);
    }
    // 2. PS3 Game Folder: PS3_GAME/PARAM.SFO 或 PARAM.SFO + USRDIR
    if path.join("PS3_GAME").join("PARAM.SFO").is_file()
        || (path.join("PARAM.SFO").is_file() && path.join("USRDIR").is_dir())
    {
        return Some(PackageKind::Ps3Folder);
    }
    // 3. Wii U NUS Folder: title.tmd / tmd
    if find_wiiu_tmd_file(path).is_some() {
        return Some(PackageKind::WiiuFolder);
    }
    // 4. Xbox 360 GOD Folder: 00007000/ 内含 STFS 头 或 8-hex TitleID/00007000/
    if find_x360_god_header(path).is_some() {
        return Some(PackageKind::Xbox360Pkg);
    }
    None
}

// =========================================================================
// 1. PS5 .ffpfsc 压缩 PFS 镜像（纯 Rust 按需块解压 + 复用 ExfatReader）
// =========================================================================

/// PS5 压缩 PFS（.ffpfsc）按需块解压虚拟只读流
struct PfscStream<R: Read + Seek> {
    inner: R,
    pfsc_base: u64,
    block_size: u64,
    uncompressed_size: u64,
    offsets: Vec<u64>,
    pos: u64,
    cached_block_idx: Option<usize>,
    cached_block_data: Vec<u8>,
}

impl<R: Read + Seek> PfscStream<R> {
    /// 定位并解析 PFSC 压缩头与块偏移索引表
    fn open(mut inner: R, file_size: u64) -> Option<Self> {
        // 在文件前 16 MB 内按 4KB 对齐搜索 "PFSC" 头（标准 PFS v2 在 0x60000 附近）
        let pfsc_base = find_pfsc_offset(&mut inner, file_size)?;
        inner.seek(SeekFrom::Start(pfsc_base)).ok()?;
        let mut hdr = [0u8; 48];
        inner.read_exact(&mut hdr).ok()?;
        if &hdr[0..4] != PFSC_MAGIC {
            return None;
        }
        let block_size = u32_le(&hdr, 12) as u64;
        let ptr_table_off = u64_le(&hdr, 24);
        let uncompressed_size = u64_le(&hdr, 40);
        if block_size == 0 || block_size > 4 * 1024 * 1024 || uncompressed_size == 0 {
            return None;
        }
        let nblocks = uncompressed_size.div_ceil(block_size) as usize;
        if nblocks == 0 || nblocks > 4_000_000 {
            return None;
        }
        let table_bytes = (nblocks + 1).checked_mul(8)?;
        if table_bytes > 64 * 1024 * 1024 {
            return None;
        }
        inner.seek(SeekFrom::Start(pfsc_base.saturating_add(ptr_table_off))).ok()?;
        let mut raw_tab = vec![0u8; table_bytes];
        inner.read_exact(&mut raw_tab).ok()?;
        let mut offsets = Vec::with_capacity(nblocks + 1);
        for chunk in raw_tab.chunks_exact(8) {
            offsets.push(u64_le(chunk, 0));
        }
        Some(Self {
            inner,
            pfsc_base,
            block_size,
            uncompressed_size,
            offsets,
            pos: 0,
            cached_block_idx: None,
            cached_block_data: Vec::new(),
        })
    }

    /// 按需读取并解压单个 PFSC 块到内存缓存（自动兼容 zlib / zstd / 原始未压缩块）
    fn load_block(&mut self, idx: usize) -> io::Result<()> {
        if self.cached_block_idx == Some(idx) {
            return Ok(());
        }
        if idx + 1 >= self.offsets.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "PFSC block out of range"));
        }
        let start = self.offsets[idx];
        let end = self.offsets[idx + 1];
        let clen = end.saturating_sub(start) as usize;
        let expected_len = self
            .block_size
            .min(self.uncompressed_size.saturating_sub((idx as u64) * self.block_size))
            as usize;

        if clen == 0 {
            self.cached_block_data = vec![0u8; expected_len];
            self.cached_block_idx = Some(idx);
            return Ok(());
        }
        if clen > 8 * 1024 * 1024 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "PFSC block too large"));
        }

        self.inner
            .seek(SeekFrom::Start(self.pfsc_base.saturating_add(start)))?;
        let mut comp = vec![0u8; clen];
        self.inner.read_exact(&mut comp)?;

        let decoded = if clen == expected_len && comp.first() != Some(&0x78) {
            comp
        } else if comp.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
            // Zstandard 压缩块
            let mut dec = ruzstd::StreamingDecoder::new(Cursor::new(&comp))
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{e:?}")))?;
            let mut out = Vec::with_capacity(expected_len);
            dec.read_to_end(&mut out)?;
            out
        } else {
            // 标准 zlib 压缩块（PS5 PFSC 默认）
            let mut out = Vec::with_capacity(expected_len);
            if ZlibDecoder::new(Cursor::new(&comp)).read_to_end(&mut out).is_ok() && !out.is_empty() {
                out
            } else {
                comp
            }
        };

        self.cached_block_data = decoded;
        self.cached_block_idx = Some(idx);
        Ok(())
    }
}

impl<R: Read + Seek> Read for PfscStream<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.uncompressed_size || buf.is_empty() {
            return Ok(0);
        }
        let mut written = 0usize;
        while written < buf.len() && self.pos < self.uncompressed_size {
            let blk_idx = (self.pos / self.block_size) as usize;
            let in_blk = (self.pos % self.block_size) as usize;
            self.load_block(blk_idx)?;
            if in_blk >= self.cached_block_data.len() {
                break;
            }
            let avail = self.cached_block_data.len() - in_blk;
            let rem_file = (self.uncompressed_size - self.pos) as usize;
            let take = (buf.len() - written).min(avail).min(rem_file);
            buf[written..written + take]
                .copy_from_slice(&self.cached_block_data[in_blk..in_blk + take]);
            written += take;
            self.pos += take as u64;
        }
        Ok(written)
    }
}

impl<R: Read + Seek> Seek for PfscStream<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let next = match pos {
            SeekFrom::Start(n) => n as i128,
            SeekFrom::Current(d) => (self.pos as i128) + (d as i128),
            SeekFrom::End(d) => (self.uncompressed_size as i128) + (d as i128),
        };
        if next < 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "negative seek"));
        }
        self.pos = (next as u64).min(self.uncompressed_size);
        Ok(self.pos)
    }
}

/// 在镜像前 16 MB 按 4KB 边界扫描 PFSC 魔数偏移
fn find_pfsc_offset<R: Read + Seek>(r: &mut R, file_size: u64) -> Option<u64> {
    let scan_limit = file_size.min(16 * 1024 * 1024);
    let mut off = 0u64;
    let mut buf = vec![0u8; 64 * 1024];
    while off < scan_limit {
        let want = ((scan_limit - off) as usize).min(buf.len());
        r.seek(SeekFrom::Start(off)).ok()?;
        let n = r.read(&mut buf[..want]).ok()?;
        if n < 4 {
            break;
        }
        for pos in (0..n.saturating_sub(4)).step_by(4096) {
            if &buf[pos..pos + 4] == PFSC_MAGIC {
                return Some(off + pos as u64);
            }
        }
        off += n as u64;
    }
    None
}

/// 解析 PS5 `.ffpfsc` 压缩 PFS 镜像
pub fn inspect_ps5_ffpfsc(path: &Path, info: &mut PackageInfo) {
    let Ok(file) = File::open(path) else {
        info.warnings.push("无法打开 .ffpfsc 镜像文件".to_string());
        return;
    };
    let Some(mut pfsc) = PfscStream::open(file, info.file_size) else {
        info.warnings.push("无法解析 .ffpfsc 镜像（可能为非标准或加密格式）".to_string());
        return;
    };
    let uncomp_sz = pfsc.uncompressed_size;
    info.extra_fields.push(KeyValue {
        key: "Uncompressed Image".to_string(),
        value: format_bytes(uncomp_sz),
    });
    inspect_exfat_reader(
        &mut pfsc,
        uncomp_sz,
        "PS5 Compressed PFS (.ffpfsc)",
        "Dump (PFSC)",
        path,
        info,
    );
}

/// 极速提取 `.ffpfsc` 封面缩略图
pub fn extract_ffpfsc_icon_from_reader<R: Read + Seek>(mut reader: R, max_size: u32) -> Option<Vec<u8>> {
    let fsize = reader.seek(SeekFrom::End(0)).ok()?;
    let mut pfsc = PfscStream::open(reader, fsize)?;
    let uncomp = pfsc.uncompressed_size;
    let target_px = if max_size > 0 { max_size } else { 256 };
    extract_exfat_icon_from_reader(&mut pfsc, uncomp, target_px)
}

// =========================================================================
// 2. PS2 / PS3 光盘 ISO (ISO9660 只读遍历)
// =========================================================================

/// ISO9660 主卷描述符（PVD）摘要信息
struct IsoPvd {
    volume_id: String,
    root_lba: u64,
    root_size: u64,
}

/// ISO9660 目录项记录
#[derive(Clone)]
struct IsoEntry {
    name: String,
    path: String,
    lba: u64,
    size: u64,
    is_dir: bool,
}

/// 读取 ISO9660 Sector 16 主卷描述符并提取卷标与根目录 LBA
fn read_iso_pvd<R: Read + Seek>(r: &mut R) -> Option<IsoPvd> {
    let pvd = read_exact_at(r, 16 * ISO_SECTOR, ISO_SECTOR as usize)?;
    if pvd[0] != 1 || &pvd[1..6] != b"CD001" || pvd[156] < 34 {
        return None;
    }
    let volume_id = String::from_utf8_lossy(&pvd[40..72]).trim().to_string();
    let root_lba = u32_le(&pvd, 156 + 2) as u64;
    let root_size = u32_le(&pvd, 156 + 10) as u64;
    Some(IsoPvd {
        volume_id,
        root_lba,
        root_size,
    })
}

/// 递归枚举 ISO9660 目录项（限制最大深度与条目数防止异常镜像死循环）
fn list_iso_dir<R: Read + Seek>(
    r: &mut R,
    lba: u64,
    size: u64,
    img_len: u64,
    prefix: &str,
    max_depth: u8,
) -> Vec<IsoEntry> {
    let cap = size.min(2 * 1024 * 1024) as usize;
    let off = lba.saturating_mul(ISO_SECTOR);
    if off >= img_len || cap == 0 {
        return Vec::new();
    }
    let Some(raw) = read_exact_at(r, off, cap.min((img_len - off) as usize)) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    let mut pos = 0usize;
    while pos < raw.len() {
        let rec_len = raw[pos] as usize;
        if rec_len == 0 {
            // 跳到下一个 2048 字节扇区边界
            let next_sec = ((pos / 2048) + 1) * 2048;
            if next_sec >= raw.len() {
                break;
            }
            pos = next_sec;
            continue;
        }
        if pos + rec_len > raw.len() || rec_len < 34 {
            break;
        }
        let rec = &raw[pos..pos + rec_len];
        pos += rec_len;

        let elba = u32_le(rec, 2) as u64;
        let esize = u32_le(rec, 10) as u64;
        let flags = rec[25];
        let name_len = rec[32] as usize;
        if 33 + name_len > rec.len() || name_len == 0 {
            continue;
        }
        let raw_name = &rec[33..33 + name_len];
        // 跳过 '.' (0x00) 和 '..' (0x01)
        if name_len == 1 && (raw_name[0] == 0x00 || raw_name[0] == 0x01) {
            continue;
        }
        let mut nm = String::from_utf8_lossy(raw_name).into_owned();
        if let Some((base, _ver)) = nm.rsplit_once(';') {
            nm = base.to_string();
        }
        nm = nm.trim_end_matches('.').to_string();
        if nm.is_empty() {
            continue;
        }
        let is_dir = (flags & 0x02) != 0;
        let full = if prefix.is_empty() {
            nm.clone()
        } else {
            format!("{prefix}/{nm}")
        };
        entries.push(IsoEntry {
            name: nm,
            path: full.clone(),
            lba: elba,
            size: esize,
            is_dir,
        });
        if is_dir && max_depth > 1 && entries.len() < 1200 {
            let sub = list_iso_dir(r, elba, esize, img_len, &full, max_depth - 1);
            entries.extend(sub);
        }
    }
    entries
}

/// 解析 PS2 光盘 `.iso`
pub fn inspect_ps2_iso(path: &Path, info: &mut PackageInfo) {
    let Ok(mut f) = File::open(path) else {
        info.warnings.push("无法打开 PS2 ISO 文件".to_string());
        return;
    };
    let Some(pvd) = read_iso_pvd(&mut f) else {
        info.warnings.push("无法读取 ISO 光盘信息".to_string());
        return;
    };
    let entries = list_iso_dir(&mut f, pvd.root_lba, pvd.root_size, info.file_size, "", 4);
    let mut game = GamePackageInfo {
        console: "PS2".to_string(),
        container: Some("PS2 Disc Image (ISO9660)".to_string()),
        category: Some("Disc Game".to_string()),
        distribution: Some("ISO Disc".to_string()),
        ..Default::default()
    };

    if !pvd.volume_id.is_empty() {
        game.raw_params.push(KeyValue {
            key: "VOLUME_ID".to_string(),
            value: pvd.volume_id.clone(),
        });
    }

    if let Some(cnf) = entries
        .iter()
        .find(|e| !e.is_dir && e.path.eq_ignore_ascii_case("SYSTEM.CNF") && e.size <= 16384)
    {
        if let Some(raw) = read_exact_at(&mut f, cnf.lba * ISO_SECTOR, cnf.size as usize) {
            let txt = String::from_utf8_lossy(&raw);
            for line in txt.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    let kk = k.trim().to_ascii_uppercase();
                    let vv = v.trim().to_string();
                    game.raw_params.push(KeyValue {
                        key: kk.clone(),
                        value: vv.clone(),
                    });
                    if kk == "BOOT2" {
                        // cdrom0:\SLUS_200.62;1 -> SLUS-20062
                        let clean = vv
                            .rsplit(['\\', '/'])
                            .next()
                            .unwrap_or(&vv)
                            .split(';')
                            .next()
                            .unwrap_or("")
                            .replace('_', "-")
                            .replace('.', "");
                        if !clean.is_empty() {
                            game.title_id = Some(clean.clone());
                            if let Some((rf, rs)) = ps2_serial_region(&clean) {
                                game.region = Some(rf.to_string());
                                game.region_short = Some(rs.to_string());
                            }
                        }
                    } else if kk == "VER" {
                        game.content_version = Some(vv.clone());
                        info.version_name = Some(vv);
                    } else if kk == "VMODE" {
                        info.extra_fields.push(KeyValue {
                            key: "Video Mode".to_string(),
                            value: vv,
                        });
                    }
                }
            }
        }
    }

    let files: Vec<GameEntryInfo> = entries
        .into_iter()
        .filter(|e| !e.is_dir)
        .map(|e| GameEntryInfo {
            path: e.path,
            size: e.size,
            size_human: format_bytes(e.size),
            codec: None,
            ..Default::default()
        })
        .collect();
    game.entry_count = Some(files.len());
    game.files = files;

    if info.app_name.is_none() {
        info.app_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(str::to_string)
            .or_else(|| (!pvd.volume_id.is_empty()).then_some(pvd.volume_id));
    }
    finalize_common_game_fields(path, info, game);
}

/// 解析 PS3 光盘 `.iso`
pub fn inspect_ps3_iso(path: &Path, info: &mut PackageInfo) {
    let Ok(mut f) = File::open(path) else {
        info.warnings.push("无法打开 PS3 ISO 文件".to_string());
        return;
    };
    let Some(pvd) = read_iso_pvd(&mut f) else {
        info.warnings.push("无法读取 ISO 光盘信息".to_string());
        return;
    };
    let entries = list_iso_dir(&mut f, pvd.root_lba, pvd.root_size, info.file_size, "", 4);
    let mut game = GamePackageInfo {
        console: "PS3".to_string(),
        container: Some("PS3 Disc Image (ISO9660)".to_string()),
        category: Some("Blu-ray Disc".to_string()),
        distribution: Some("ISO Disc".to_string()),
        ..Default::default()
    };

    for e in &entries {
        if e.is_dir {
            continue;
        }
        let upper = e.path.to_ascii_uppercase();
        if upper.ends_with("PARAM.SFO") && e.size > 0 && e.size <= 512 * 1024 {
            if let Some(raw) = read_exact_at(&mut f, e.lba * ISO_SECTOR, e.size as usize) {
                let sfo = parse_sfo(&raw);
                apply_param_sfo_pub(&sfo, "", path, info, &mut game);
                if let Some(fw) = sfo.get("PS3_SYSTEM_VER") {
                    let fws = fmt_fw32(fw);
                    game.required_firmware = Some(fws.clone());
                    info.min_os = Some(format!("PS3 FW {fws}"));
                }
            }
        } else if upper.ends_with("ICON0.PNG") && e.size > 64 && e.size <= 8 * 1024 * 1024 && info.icon_png_bytes.is_none() {
            if let Some(raw) = read_exact_at(&mut f, e.lba * ISO_SECTOR, e.size as usize) {
                info.icon_png_bytes = Some(raw.clone());
                if let Some(m) = encode_media_image(&e.path, &raw, 512) {
                    game.media_images.push(m);
                }
            }
        } else if upper.ends_with("PIC1.PNG") && e.size > 64 && e.size <= 8 * 1024 * 1024 && game.background_png_base64.is_none() {
            if let Some(raw) = read_exact_at(&mut f, e.lba * ISO_SECTOR, e.size as usize) {
                if let Some(m) = encode_media_image(&e.path, &raw, 960) {
                    game.background_png_base64 = Some(m.png_base64.clone());
                    game.media_images.push(m);
                }
            }
        }
    }

    let files: Vec<GameEntryInfo> = entries
        .into_iter()
        .filter(|e| !e.is_dir)
        .map(|e| GameEntryInfo {
            path: e.path,
            size: e.size,
            size_human: format_bytes(e.size),
            codec: None,
            ..Default::default()
        })
        .collect();
    game.entry_count = Some(files.len());
    game.files = files;

    finalize_common_game_fields(path, info, game);
}

// =========================================================================
// 3. Xbox 360 光盘 ISO (XDVDFS)
// =========================================================================

/// 在常见 XGD2 / XGD3 / XISO 分区偏移中定位 XDVDFS 魔数基址
fn find_xdvdfs_base<R: Read + Seek>(r: &mut R, img_len: u64) -> Option<u64> {
    // 常见 XDVDFS 分区基址（红盘 / XGD2 / XGD3 / 标准 XISO）
    for base in [0u64, 0x0FD9_0000, 0x0208_0000, 0x1830_0000] {
        let magic_off = base.saturating_add(32 * ISO_SECTOR);
        if magic_off + 20 > img_len {
            continue;
        }
        if let Some(buf) = read_exact_at(r, magic_off, 20) {
            if buf.as_slice() == XDVDFS_MAGIC {
                return Some(base);
            }
        }
    }
    None
}

/// 解析 Xbox 360 光盘 `.iso` (XDVDFS)
pub fn inspect_xbox360_iso(path: &Path, info: &mut PackageInfo) {
    let Ok(mut f) = File::open(path) else {
        info.warnings.push("无法打开 Xbox 360 ISO 文件".to_string());
        return;
    };
    let Some(base) = find_xdvdfs_base(&mut f, info.file_size) else {
        info.warnings.push("无法读取 Xbox 360 光盘信息".to_string());
        return;
    };
    let Some(sec) = read_exact_at(&mut f, base + 32 * ISO_SECTOR, 0x20) else {
        return;
    };
    let root_sec = u32_le(&sec, 0x14) as u64;
    let root_size = u32_le(&sec, 0x18) as u64;

    let mut files: Vec<(String, u64, u64)> = Vec::new();
    walk_xdvdfs(&mut f, base, root_sec, root_size, "", 0, &mut files);

    let mut game = GamePackageInfo {
        console: "Xbox 360".to_string(),
        container: Some("Xbox 360 Disc Image (XDVDFS)".to_string()),
        category: Some("Xbox 360 Disc".to_string()),
        distribution: Some("ISO Disc".to_string()),
        entry_count: Some(files.len()),
        ..Default::default()
    };

    if let Some((_, xex_sec, _)) = files.iter().find(|(n, _, _)| n.eq_ignore_ascii_case("default.xex")) {
        if let Some(meta) = read_xex2_exec_meta(&mut f, base + xex_sec * ISO_SECTOR) {
            if !meta.title_id.is_empty() {
                game.title_id = Some(meta.title_id.clone());
                game.raw_params.push(KeyValue { key: "TitleID".to_string(), value: meta.title_id });
            }
            if !meta.media_id.is_empty() {
                game.media_id = Some(meta.media_id.clone());
                game.raw_params.push(KeyValue { key: "MediaID".to_string(), value: meta.media_id });
            }
            if !meta.version.is_empty() {
                game.content_version = Some(meta.version.clone());
                info.version_name = Some(meta.version);
            }
            if !meta.base_version.is_empty() {
                game.master_version = Some(meta.base_version);
            }
            if meta.disc_count > 1 && meta.disc_num > 0 {
                info.extra_fields.push(KeyValue {
                    key: "Disc".to_string(),
                    value: format!("Disc {} / {}", meta.disc_num, meta.disc_count),
                });
            }
        }
    }

    if let Some((tu, _, _)) = files.iter().find(|(n, _, _)| n.to_ascii_uppercase().starts_with("$TITLEUPDATE/")) {
        info.extra_fields.push(KeyValue {
            key: "Title Update".to_string(),
            value: tu.rsplit('/').next().unwrap_or(tu).to_string(),
        });
    }

    game.files = files
        .into_iter()
        .take(500)
        .map(|(p, _, sz)| GameEntryInfo {
            path: p,
            size: sz,
            size_human: format_bytes(sz),
            codec: None,
            ..Default::default()
        })
        .collect();

    if info.app_name.is_none() {
        info.app_name = path.file_stem().and_then(|s| s.to_str()).map(str::to_string);
    }
    finalize_common_game_fields(path, info, game);
}

/// 递归遍历 Xbox 360 XDVDFS 二叉目录树并收集文件路径与扇区偏移
fn walk_xdvdfs<R: Read + Seek>(
    r: &mut R,
    base: u64,
    sector: u64,
    size: u64,
    prefix: &str,
    depth: u8,
    out: &mut Vec<(String, u64, u64)>,
) {
    if depth > 6 || size == 0 || size > 4 * 1024 * 1024 || out.len() >= 1500 {
        return;
    }
    let off = base.saturating_add(sector.saturating_mul(ISO_SECTOR));
    let Some(data) = read_exact_at(r, off, size as usize) else {
        return;
    };
    let mut visited = BTreeSet::new();
    let mut stack = vec![0usize];
    let mut subdirs = Vec::new();

    while let Some(node_off) = stack.pop() {
        if node_off + 14 > data.len() || !visited.insert(node_off) {
            continue;
        }
        let left = u16_le(&data, node_off) as usize;
        let right = u16_le(&data, node_off + 2) as usize;
        let fsec = u32_le(&data, node_off + 4) as u64;
        let fsize = u32_le(&data, node_off + 8) as u64;
        let attrs = data[node_off + 12];
        let nlen = data[node_off + 13] as usize;
        if nlen == 0 || node_off + 14 + nlen > data.len() {
            continue;
        }
        let name = String::from_utf8_lossy(&data[node_off + 14..node_off + 14 + nlen]).into_owned();
        if !name.is_empty() && !name.contains('\0') {
            let full = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            if (attrs & 0x10) != 0 {
                subdirs.push((full, fsec, fsize));
            } else {
                out.push((full, fsec, fsize));
            }
        }
        if left != 0 && left != 0xFFFF {
            stack.push(left * 4);
        }
        if right != 0 && right != 0xFFFF {
            stack.push(right * 4);
        }
    }

    for (sub_path, ssec, ssz) in subdirs {
        walk_xdvdfs(r, base, ssec, ssz, &sub_path, depth + 1, out);
    }
}

// =========================================================================
// 4. 游戏解包目录解析器（PS5 App / PS3 Folder / Wii U NUS / Xbox 360 GOD）
// =========================================================================

/// 解析 PS5 解包游戏目录（含 `sce_sys/param.json`）
pub fn inspect_ps5_folder(path: &Path, info: &mut PackageInfo) {
    let mut game = GamePackageInfo {
        console: "PS5".to_string(),
        container: Some("PS5 App Folder".to_string()),
        distribution: Some("Extracted Folder".to_string()),
        ..Default::default()
    };

    let sys_dir = path.join("sce_sys");
    if let Ok(raw) = fs::read(sys_dir.join("param.json")) {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&raw) {
            apply_param_json_pub(&val, "", info, &mut game);
        }
    }
    if let Ok(raw) = fs::read(sys_dir.join("icon0.png")) {
        info.icon_png_bytes = Some(raw.clone());
        if let Some(m) = encode_media_image("sce_sys/icon0.png", &raw, 512) {
            game.media_images.push(m);
        }
    }
    for bg_name in ["pic1.png", "pic0.png", "pic2.png", "shareoverlayimage.png"] {
        if let Ok(raw) = fs::read(sys_dir.join(bg_name)) {
            if let Some(m) = encode_media_image(&format!("sce_sys/{bg_name}"), &raw, 1280) {
                if (game.background_png_base64.is_none() || bg_name == "pic1.png")
                    && bg_name != "shareoverlayimage.png"
                {
                    game.background_png_base64 = Some(m.png_base64.clone());
                }
                game.media_images.push(m);
            }
        }
    }
    // 奖杯检测（sce_sys/trophy2/npwr... 或 sce_sys/trophy00.ucp/.trp）
    for cand in [
        sys_dir.join("trophy00.ucp"),
        sys_dir.join("trophy2").join("trophy00.ucp"),
        sys_dir.join("trophy").join("trophy00.trp"),
    ] {
        if let Ok(raw) = fs::read(&cand) {
            let l = cand.to_string_lossy().to_ascii_lowercase();
            game.trophies = if l.ends_with(".ucp") {
                parse_ucp_trophies(&raw)
            } else {
                parse_trp_trophies(&raw, None)
            };
            if game.trophies.is_some() {
                break;
            }
        }
    }

    collect_dir_game_files(path, path, 0, &mut game.files);
    game.entry_count = Some(game.files.len());
    finalize_common_game_fields(path, info, game);
}

/// 解析 PS3 游戏目录（`PS3_GAME/` 或根 `PARAM.SFO`）
pub fn inspect_ps3_folder(path: &Path, info: &mut PackageInfo) {
    let base = if path.join("PS3_GAME").join("PARAM.SFO").is_file() {
        path.join("PS3_GAME")
    } else {
        path.to_path_buf()
    };
    let mut game = GamePackageInfo {
        console: "PS3".to_string(),
        container: Some("PS3 Game Folder".to_string()),
        distribution: Some("Extracted Folder".to_string()),
        ..Default::default()
    };

    if let Ok(raw) = fs::read(base.join("PARAM.SFO")) {
        let sfo = parse_sfo(&raw);
        apply_param_sfo_pub(&sfo, "", path, info, &mut game);
        if let Some(fw) = sfo.get("PS3_SYSTEM_VER") {
            let fws = fmt_fw32(fw);
            game.required_firmware = Some(fws.clone());
            info.min_os = Some(format!("PS3 FW {fws}"));
        }
    }
    if let Ok(raw) = fs::read(base.join("ICON0.PNG")) {
        info.icon_png_bytes = Some(raw.clone());
        if let Some(m) = encode_media_image("ICON0.PNG", &raw, 512) {
            game.media_images.push(m);
        }
    }
    if let Ok(raw) = fs::read(base.join("PIC1.PNG")) {
        if let Some(m) = encode_media_image("PIC1.PNG", &raw, 960) {
            game.background_png_base64 = Some(m.png_base64.clone());
            game.media_images.push(m);
        }
    }

    collect_dir_game_files(path, path, 0, &mut game.files);
    game.entry_count = Some(game.files.len());
    finalize_common_game_fields(path, info, game);
}

/// 解析 Wii U NUS 目录（`title.tmd` + 8 位十六进制内容文件）
pub fn inspect_wiiu_folder(path: &Path, info: &mut PackageInfo) {
    let Some(tmd_path) = find_wiiu_tmd_file(path) else {
        info.warnings.push("未找到 Wii U title.tmd 文件".to_string());
        return;
    };
    let Ok(raw) = fs::read(&tmd_path) else {
        info.warnings.push("读取 Wii U TMD 失败".to_string());
        return;
    };
    let Some((tid, version, title_type, content_count)) = parse_wiiu_tmd(&raw) else {
        info.warnings.push("无效的 Wii U TMD 格式".to_string());
        return;
    };

    let cat = match title_type {
        0x0000_0001 | 0x0005_0000 => "Base Game (NUS)",
        0x0005_000E => "Update (Patch)",
        0x0005_000C => "DLC / Add-On",
        _ => "Wii U Title",
    };

    let mut game = GamePackageInfo {
        console: "Wii U".to_string(),
        container: Some("Wii U NUS Folder".to_string()),
        title_id: Some(tid.clone()),
        category: Some(cat.to_string()),
        distribution: Some("NUS Dump".to_string()),
        content_version: Some(format!("v{version}")),
        ..Default::default()
    };
    info.version_name = Some(format!("v{version}"));
    game.raw_params.push(KeyValue { key: "TitleID".to_string(), value: tid });
    game.raw_params.push(KeyValue { key: "TitleVersion".to_string(), value: version.to_string() });
    game.raw_params.push(KeyValue { key: "TMDContents".to_string(), value: content_count.to_string() });

    collect_dir_game_files(path, path, 0, &mut game.files);
    game.entry_count = Some(game.files.len());
    if info.app_name.is_none() {
        info.app_name = path.file_name().and_then(|s| s.to_str()).map(str::to_string);
    }
    finalize_common_game_fields(path, info, game);
}

/// 解析 Xbox 360 GOD 目录（`00007000/<STFS>` + `<STFS>.data/Data0000...`）
pub fn inspect_xbox360_god_folder(path: &Path, info: &mut PackageInfo) {
    let Some(hdr_file) = find_x360_god_header(path) else {
        info.warnings.push("未找到有效的 Xbox 360 游戏文件".to_string());
        return;
    };
    super::game_xbox::inspect_xbox360_file(&hdr_file, info);
    if let Some(ref mut game) = info.game {
        game.container = Some("Xbox 360 GOD Folder".to_string());
        let data_dir = PathBuf::from(format!("{}.data", hdr_file.display()));
        if data_dir.is_dir() {
            let mut acc: BTreeMap<&'static str, (&'static str, u64)> = BTreeMap::new();
            let mut total = 0u64;
            let mut part_cnt = 0usize;
            if let Ok(rd) = fs::read_dir(&data_dir) {
                let mut entries: Vec<_> = rd.flatten().collect();
                entries.sort_by_key(|e| e.file_name());
                for ent in entries {
                    if let Ok(md) = ent.metadata() {
                        if md.is_file() {
                            part_cnt += 1;
                            let sz = md.len();
                            total = total.saturating_add(sz);
                            game.files.push(GameEntryInfo {
                                path: format!("data/{}", ent.file_name().to_string_lossy()),
                                size: sz,
                                size_human: format_bytes(sz),
                                codec: Some("GOD Data".to_string()),
                                ..Default::default()
                            });
                        }
                    }
                }
            }
            if part_cnt > 0 {
                info.extra_fields.push(KeyValue {
                    key: "Data Parts".to_string(),
                    value: format!("{part_cnt} parts ({})", format_bytes(total)),
                });
                acc.insert("binary", ("GOD Data Parts", total));
                info.size_breakdown = finalize_size_breakdown(acc, total);
                game.entry_count = Some(game.files.len());
            }
        }
    }
}

/// 快速提取游戏光盘/目录图标（供缩略图调用）
pub fn extract_game_iso_or_folder_icon(path: &Path, max_size: u32) -> Option<Vec<u8>> {
    let target_px = if max_size > 0 { max_size } else { 256 };
    if path.is_dir() {
        for cand in [
            path.join("sce_sys").join("icon0.png"),
            path.join("PS3_GAME").join("ICON0.PNG"),
            path.join("ICON0.PNG"),
        ] {
            if let Ok(raw) = fs::read(&cand) {
                return normalize_icon_to_png(&raw, target_px);
            }
        }
        if let Some(hdr) = find_x360_god_header(path) {
            if let Ok(f) = File::open(hdr) {
                return super::game_xbox::extract_xbox360_icon_from_reader(f, target_px);
            }
        }
        return None;
    }

    // PS3 光盘 ISO：直接定位 ISO9660 中的 PS3_GAME/ICON0.PNG
    if path.is_file() {
        let mut f = File::open(path).ok()?;
        let len = f.metadata().ok()?.len();
        let pvd = read_iso_pvd(&mut f)?;
        let entries = list_iso_dir(&mut f, pvd.root_lba, pvd.root_size, len, "", 3);
        if let Some(ic) = entries.iter().find(|e| {
            !e.is_dir && e.path.to_ascii_uppercase().ends_with("ICON0.PNG") && e.size > 64 && e.size <= 8 * 1024 * 1024
        }) {
            let raw = read_exact_at(&mut f, ic.lba * ISO_SECTOR, ic.size as usize)?;
            return normalize_icon_to_png(&raw, target_px);
        }
    }
    None
}

/// 在 Wii U NUS 目录中查找 title.tmd / tmd 元数据文件
fn find_wiiu_tmd_file(dir: &Path) -> Option<PathBuf> {
    let rd = fs::read_dir(dir).ok()?;
    for ent in rd.flatten() {
        let p = ent.path();
        if !p.is_file() {
            continue;
        }
        let low = ent.file_name().to_string_lossy().to_ascii_lowercase();
        if low == "title.tmd" || low == "tmd" || (low.starts_with("tmd.") && low[4..].chars().all(|c| c.is_ascii_digit())) {
            return Some(p);
        }
    }
    None
}

/// 解析 Wii U 二进制 TMD 文件提取 Title ID、版本、类型高字与内容数
fn parse_wiiu_tmd(raw: &[u8]) -> Option<(String, u16, u32, u16)> {
    if raw.len() < 0x200 {
        return None;
    }
    let sigtype = u32_be(raw, 0);
    let siglen: usize = match sigtype {
        0x10000 => 0x200,
        0x10001 | 0x10004 => 0x100,
        0x10002 => 0x3C,
        0x10003 => 0x40,
        _ => return None,
    };
    let h = (4 + siglen).div_ceil(64) * 64;
    if h + 0xA4 > raw.len() {
        return None;
    }
    let tid: String = raw[h + 0x4C..h + 0x54]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect();
    // Wii U Title ID 高 32 位决定类型：00050000=本体, 0005000E=补丁, 0005000C=DLC
    let title_high = u32_be(raw, h + 0x4C);
    let version = u16::from_be_bytes([raw[h + 0x9C], raw[h + 0x9D]]);
    let count = u16::from_be_bytes([raw[h + 0x9E], raw[h + 0x9F]]);
    if count == 0 || count > 4096 {
        return None;
    }
    Some((tid, version, title_high, count))
}

/// 在 Xbox 360 GOD 目录结构（00007000/）中定位 STFS 头文件
fn find_x360_god_header(dir: &Path) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if dir.file_name().and_then(|s| s.to_str()) == Some("00007000") {
        candidates.push(dir.to_path_buf());
    } else if dir.join("00007000").is_dir() {
        candidates.push(dir.join("00007000"));
    } else if let Ok(rd) = fs::read_dir(dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_dir() {
                let nm = ent.file_name().to_string_lossy().into_owned();
                if nm.len() == 8 && nm.chars().all(|c| c.is_ascii_hexdigit()) && p.join("00007000").is_dir() {
                    candidates.push(p.join("00007000"));
                }
            }
        }
    }
    for cdir in candidates {
        if let Ok(rd) = fs::read_dir(&cdir) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_file() {
                    if let Ok(mut f) = File::open(&p) {
                        let mut m = [0u8; 4];
                        if f.read_exact(&mut m).is_ok() && super::game_xbox::is_xbox360_magic(&m) {
                            return Some(p);
                        }
                    }
                }
            }
        }
    }
    None
}

/// 收集解包游戏目录内的文件列表用于 Files 标签页展示
fn collect_dir_game_files(root: &Path, cur: &Path, depth: u8, out: &mut Vec<GameEntryInfo>) {
    if depth > 4 || out.len() >= 400 {
        return;
    }
    let Ok(rd) = fs::read_dir(cur) else {
        return;
    };
    let mut items: Vec<_> = rd.flatten().collect();
    items.sort_by_key(|e| e.file_name());
    for ent in items {
        if out.len() >= 400 {
            break;
        }
        let p = ent.path();
        let Ok(md) = ent.metadata() else {
            continue;
        };
        if md.is_file() {
            let rel = p
                .strip_prefix(root)
                .map(|r| r.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| ent.file_name().to_string_lossy().into_owned());
            out.push(GameEntryInfo {
                path: rel,
                size: md.len(),
                size_human: format_bytes(md.len()),
                codec: None,
                ..Default::default()
            });
        } else if md.is_dir() {
            collect_dir_game_files(root, &p, depth + 1, out);
        }
    }
}

/// 根据 PS2 光盘序列号前缀（SLUS/SLES/SLPS 等）推断发行区服
fn ps2_serial_region(serial: &str) -> Option<(&'static str, &'static str)> {
    let up = serial.to_ascii_uppercase();
    if up.starts_with("SLUS") || up.starts_with("SCUS") {
        Some(("Americas", "US"))
    } else if up.starts_with("SLES") || up.starts_with("SCES") {
        Some(("Europe", "EU"))
    } else if up.starts_with("SLPS") || up.starts_with("SLPM") || up.starts_with("SCPS") {
        Some(("Japan", "JP"))
    } else if up.starts_with("SLKA") || up.starts_with("SCAJ") {
        Some(("Asia", "AS"))
    } else {
        None
    }
}

fn read_exact_at<R: Read + Seek>(r: &mut R, off: u64, len: usize) -> Option<Vec<u8>> {
    if len == 0 || len > 16 * 1024 * 1024 {
        return None;
    }
    r.seek(SeekFrom::Start(off)).ok()?;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf).ok()?;
    Some(buf)
}

fn u16_le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32_le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn u32_be(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn u64_le(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap_or([0; 8]))
}
