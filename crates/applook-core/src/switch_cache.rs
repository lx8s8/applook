//! 跨平台 Nintendo Switch 在线封面 / 图集 / 官方元数据统一拉取与磁盘缓存引擎
//! - 统一磁盘缓存布局（与 Windows C# `SwitchMetadataFetcher.cs` 100% 字节级兼容）：
//!   `<CACHE_ROOT>/<BASE_TID>/{icon.jpg|icon.png, meta.json, banner.jpg, screen_1..4.jpg, .complete}`
//! - 传输层抽象为 `SwitchHttpClient` trait，并支持宿主通过 C FFI 注入原生 HTTP 回调
//!   （macOS 使用原生 `URLSession` 自动适配系统代理与 App Sandbox，Linux/CLI 默认使用 `curl`）
//! - 支持 Base/Update/DLC 本体 Title ID 映射、多进程唯一临时文件原子落盘、
//!   半截缓存自动续补（缩略图仅拉 `icon.jpg`，预览页补全 `meta.json`/横幅/截图）与 10 分钟内存+磁盘 404 负缓存

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde::Serialize;

use crate::formats::game_switch::{
    extract_switch_title_id_from_path, is_switch_title_id, switch_base_title_id_candidates,
};
use crate::model::format_bytes;
pub use crate::net::{
    register_native_http_getter, DefaultHttpClient as DefaultSwitchHttpClient, HttpClient as SwitchHttpClient,
    HttpFetchOutcome, NativeHttpFreeFn, NativeHttpGetFn,
};

/// 默认单次网络请求超时时间（毫秒）
pub const DEFAULT_HTTP_TIMEOUT_MS: u64 = 6500;
/// 缩略图极速通道超时时间（毫秒），防止文件管理器长时间阻塞
pub const THUMBNAIL_HTTP_TIMEOUT_MS: u64 = 2800;
/// 单张封面/截图下载字节上限（6 MB）
const MAX_IMAGE_BYTES: usize = 6 * 1024 * 1024;
/// 元数据 JSON 下载字节上限（512 KB）
const MAX_META_BYTES: usize = 512 * 1024;
/// 最多缓存的 eShop 截图数量
const MAX_SCREENSHOTS: usize = 4;
/// 404 短期负缓存有效期（10 分钟）
const NEGATIVE_CACHE_TTL: Duration = Duration::from_secs(10 * 60);

static SWITCH_CACHE_DIR_OVERRIDE: OnceLock<RwLock<Option<PathBuf>>> = OnceLock::new();
static NEGATIVE_MEMORY_CACHE: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
static TMP_FILE_SEQ: AtomicU64 = AtomicU64::new(1);

/// 单个已缓存或已拉取的 Switch 媒体图片条目
#[derive(Debug, Clone)]
pub struct SwitchCachedImage {
    pub name: String,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub mime_type: &'static str,
    pub size_human: String,
}

/// Nintendo Switch 在线与本地磁盘缓存聚合元数据模型
#[derive(Debug, Clone, Default)]
pub struct SwitchOnlineMetadata {
    pub base_title_id: String,
    pub name: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub intro: Option<String>,
    pub description: Option<String>,
    pub categories: Vec<String>,
    pub languages: Vec<String>,
    pub players: Option<u64>,
    pub nsu_id: Option<String>,
    pub icon_bytes: Option<Vec<u8>>,
    pub images: Vec<SwitchCachedImage>,
    pub from_cache: bool,
    pub is_complete: bool,
}

/// 与 `render_game.rs` 中 `window.__applookApplySwitchMeta` 严格对齐的前端 JSON 载荷
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitchFrontendPayload {
    pub base_title_id: String,
    pub from_cache: bool,
    pub is_complete: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    pub languages: Vec<String>,
    pub categories: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_data_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_data_url: Option<String>,
    pub images: Vec<SwitchFrontendImage>,
}

/// 前端图集条目 JSON 结构
#[derive(Debug, Clone, Serialize)]
pub struct SwitchFrontendImage {
    pub name: String,
    pub src: String,
    pub meta: String,
}

/// 目录批量预缓存统计结果
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecacheReport {
    pub total_files: usize,
    pub matched_titles: usize,
    pub cached_count: usize,
}

impl SwitchOnlineMetadata {
    /// 转换为前端 `window.__applookApplySwitchMeta` 可直接消费的 JSON 载荷（全部内联为 Data URL，无跨域污染）
    pub fn to_frontend_payload(&self) -> SwitchFrontendPayload {
        let icon_data_url = self.icon_bytes.as_deref().map(bytes_to_data_url);
        let banner_data_url = self
            .images
            .iter()
            .find(|img| img.name.eq_ignore_ascii_case("banner.jpg") || img.name.eq_ignore_ascii_case("banner.png"))
            .map(|img| bytes_to_data_url(&img.bytes));

        let images = self
            .images
            .iter()
            .map(|img| {
                let meta = if img.width > 0 && img.height > 0 {
                    format!("{} × {} · {}", img.width, img.height, img.size_human)
                } else {
                    img.size_human.clone()
                };
                SwitchFrontendImage {
                    name: img.name.clone(),
                    src: bytes_to_data_url(&img.bytes),
                    meta,
                }
            })
            .collect();

        SwitchFrontendPayload {
            base_title_id: self.base_title_id.clone(),
            from_cache: self.from_cache,
            is_complete: self.is_complete,
            name: self.name.clone(),
            publisher: self.publisher.clone(),
            release_date: self.release_date.clone(),
            languages: self.languages.clone(),
            categories: self.categories.clone(),
            icon_data_url,
            banner_data_url,
            images,
        }
    }
}

/// 注册外部指定的 Switch 封面/元数据缓存目录（供 Windows Shell AppContainer、macOS 沙箱扩展或测试注入）
pub fn set_switch_cache_dir(dir: PathBuf) {
    let lock = SWITCH_CACHE_DIR_OVERRIDE.get_or_init(|| RwLock::new(None));
    if let Ok(mut guard) = lock.write() {
        *guard = Some(dir);
    }
}

/// 推算用户真实主目录（在 macOS App Sandbox 下自动剥离 `/Library/Containers/<id>/Data` 恢复真实用户目录）
pub fn real_home_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let raw = std::env::var("HOME").ok()?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        #[cfg(target_os = "macos")]
        {
            if let Some(pos) = trimmed.find("/Library/Containers/") {
                let real = &trimmed[..pos];
                if !real.is_empty() {
                    return Some(PathBuf::from(real));
                }
            }
        }
        Some(PathBuf::from(trimmed))
    }
}

/// 返回本机 Switch 封面/元数据缓存主写入根目录
pub fn primary_switch_cache_dir() -> Option<PathBuf> {
    if let Some(lock) = SWITCH_CACHE_DIR_OVERRIDE.get() {
        if let Ok(guard) = lock.read() {
            if let Some(dir) = guard.as_ref() {
                return Some(dir.clone());
            }
        }
    }
    if let Ok(env_dir) = std::env::var("APPLOOK_SWITCH_CACHE_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let trimmed = local.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed).join("AppLook").join("cache").join("switch"));
            }
        }
        if let Some(home) = real_home_dir() {
            return Some(
                home.join("AppData")
                    .join("Local")
                    .join("AppLook")
                    .join("cache")
                    .join("switch"),
            );
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        real_home_dir().map(|h| h.join("Library").join("Caches").join("AppLook").join("switch"))
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
            let trimmed = xdg.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed).join("applook").join("switch"));
            }
        }
        real_home_dir().map(|h| h.join(".cache").join("applook").join("switch"))
    }
}

/// 返回 AppLook 本地 Switch 图集/元数据缓存候选根目录列表（按优先级去重）
pub fn switch_cache_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut push_unique = |p: PathBuf| {
        if !p.as_os_str().is_empty() && !roots.iter().any(|x| x == &p) {
            roots.push(p);
        }
    };

    if let Some(primary) = primary_switch_cache_dir() {
        push_unique(primary);
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            push_unique(PathBuf::from(local).join("AppLook").join("cache").join("switch"));
        }
        if let Ok(prof) = std::env::var("USERPROFILE") {
            push_unique(
                PathBuf::from(prof)
                    .join("AppData")
                    .join("Local")
                    .join("AppLook")
                    .join("cache")
                    .join("switch"),
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(real_home) = real_home_dir() {
            push_unique(real_home.join("Library").join("Caches").join("AppLook").join("switch"));
            push_unique(real_home.join(".cache").join("applook").join("switch"));
        }
        if let Ok(home) = std::env::var("HOME") {
            push_unique(PathBuf::from(&home).join("Library").join("Caches").join("AppLook").join("switch"));
            push_unique(PathBuf::from(&home).join(".cache").join("applook").join("switch"));
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.trim().is_empty() {
            push_unique(PathBuf::from(xdg).join("applook").join("switch"));
        }
    }
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        push_unique(PathBuf::from(home).join(".cache").join("applook").join("switch"));
    }
    roots
}

/// 在所有候选缓存目录中定位指定 Title ID（自动映射 Base/Update/DLC）对应的缓存目录
pub fn find_cached_switch_dir(tid: &str) -> Option<(String, PathBuf)> {
    let roots = switch_cache_roots();
    let cands = switch_base_title_id_candidates(tid);
    for root in &roots {
        for cand in &cands {
            let dir = root.join(cand);
            if dir.is_dir() {
                return Some((cand.clone(), dir));
            }
        }
    }
    None
}

/// 从本地缓存目录极速读取指定 Title ID 的主封面字节
pub fn load_cached_switch_icon_bytes(tid: &str) -> Option<Vec<u8>> {
    let (_, dir) = find_cached_switch_dir(tid)?;
    for name in ["icon.jpg", "icon.png"] {
        if let Some(bytes) = try_read_valid_image_file(&dir.join(name)) {
            return Some(bytes);
        }
    }
    None
}

/// 判断指定 Title ID 的本地缓存是否已完整拉齐（含 `.complete` 标记，或同时存在封面/元数据/横幅）
pub fn is_switch_cache_complete(tid: &str) -> bool {
    let Some((_, dir)) = find_cached_switch_dir(tid) else {
        return false;
    };
    if dir.join(".complete").is_file() {
        return true;
    }
    let has_icon =
        try_read_valid_image_file(&dir.join("icon.jpg")).is_some()
            || try_read_valid_image_file(&dir.join("icon.png")).is_some();
    let has_meta = dir.join("meta.json").is_file();
    let has_banner = try_read_valid_image_file(&dir.join("banner.jpg")).is_some();
    has_icon && has_meta && has_banner
}

/// 同步从本地磁盘缓存加载 Switch 元数据与图集（0 ms 离线命中，标注 `is_complete` 以支持半截缓存续补）
pub fn try_load_from_cache(tid: &str) -> Option<SwitchOnlineMetadata> {
    let roots = switch_cache_roots();
    let cands = switch_base_title_id_candidates(tid);
    for root in &roots {
        for base_tid in &cands {
            let dir = root.join(base_tid);
            if !dir.is_dir() {
                continue;
            }
            let icon_bytes = try_read_valid_image_file(&dir.join("icon.jpg"))
                .or_else(|| try_read_valid_image_file(&dir.join("icon.png")));
            let meta_path = dir.join("meta.json");
            let meta_raw = fs::read(&meta_path).ok().filter(|b| b.len() > 2);
            if icon_bytes.is_none() && meta_raw.is_none() {
                continue;
            }

            let has_banner = try_read_valid_image_file(&dir.join("banner.jpg")).is_some();
            let is_complete = dir.join(".complete").is_file()
                || (icon_bytes.is_some() && meta_raw.is_some() && has_banner);

            let mut meta = SwitchOnlineMetadata {
                base_title_id: base_tid.clone(),
                icon_bytes: icon_bytes.clone(),
                from_cache: true,
                is_complete,
                ..Default::default()
            };

            if let Some(raw) = meta_raw.as_deref() {
                let _ = parse_nlib_metadata(raw, &mut meta);
            }
            if let Some(ib) = icon_bytes {
                add_image_if_valid(&mut meta.images, "cover.jpg", ib);
            }
            for fname in ["banner.jpg", "screen_1.jpg", "screen_2.jpg", "screen_3.jpg", "screen_4.jpg"] {
                if let Some(bytes) = try_read_valid_image_file(&dir.join(fname)) {
                    add_image_if_valid(&mut meta.images, fname, bytes);
                }
            }

            if meta.icon_bytes.is_some() || meta.name.is_some() {
                return Some(meta);
            }
        }
    }
    None
}

/// 统一拉取并持久化缓存 Switch 官方封面、横幅、截图与元数据（支持半截缓存自动续补与 404 负缓存）
/// - `icon_only = true`：缩略图极速模式，仅拉取并落盘 `icon.jpg`（不写 `.complete`，后续预览页自动补齐图集与元数据）
/// - `icon_only = false`：完整预览模式，先并行拉取 `icon.jpg` + `meta.json` 并回调 `on_partial`，再并行补全横幅与最多 4 张截图并写入 `.complete`
pub fn fetch_switch_metadata_with_client<C, F>(
    title_id: &str,
    client: &C,
    icon_only: bool,
    timeout_ms: u64,
    mut on_partial: F,
) -> Option<SwitchOnlineMetadata>
where
    C: SwitchHttpClient,
    F: FnMut(&SwitchOnlineMetadata),
{
    let cached = try_load_from_cache(title_id);
    if let Some(ref c) = cached {
        if icon_only && c.icon_bytes.is_some() {
            return Some(c.clone());
        }
        if !icon_only && c.is_complete {
            return Some(c.clone());
        }
    }

    let cands = switch_base_title_id_candidates(title_id);
    if cands.is_empty() {
        return cached;
    }
    let primary_key = cands[0].clone();

    // 命中 10 分钟内存或磁盘负缓存时直接跳过网络等待
    if cached.is_none() && is_negative_cached(&primary_key) {
        return None;
    }

    let cache_root = primary_switch_cache_dir();
    let mut hit_tid = cached.as_ref().map(|c| c.base_title_id.clone());
    let mut icon_bytes = cached.as_ref().and_then(|c| c.icon_bytes.clone());
    let mut meta_json_bytes: Option<Vec<u8>> = None;

    if let Some(ref htid) = hit_tid {
        if let Some((_, dir)) = find_cached_switch_dir(htid) {
            if let Ok(raw) = fs::read(dir.join("meta.json")) {
                if raw.len() > 10 && raw[0] == b'{' {
                    meta_json_bytes = Some(raw);
                }
            }
        }
    }

    let mut saw_not_found = false;
    let mut saw_transport_error = false;

    let need_meta = !icon_only && meta_json_bytes.is_none();
    if icon_bytes.is_none() || need_meta {
        let search_list: Vec<String> = match hit_tid.as_ref() {
            Some(h) => vec![h.clone()],
            None => cands.clone(),
        };

        for cand in &search_list {
            let need_icon_now = icon_bytes.is_none();
            let need_meta_now = !icon_only && meta_json_bytes.is_none();

            let (tf_res, meta_res) = std::thread::scope(|s| {
                let h_icon = if need_icon_now {
                    let url = format!("https://tinfoil.media/ti/{cand}/512/512/");
                    Some(s.spawn(move || client.get(&url, timeout_ms, MAX_IMAGE_BYTES)))
                } else {
                    None
                };
                let h_meta = if need_meta_now {
                    let url = format!("https://api.nlib.cc/nx/{cand}");
                    Some(s.spawn(move || client.get(&url, timeout_ms, MAX_META_BYTES)))
                } else {
                    None
                };
                (
                    h_icon.and_then(|h| h.join().ok()),
                    h_meta.and_then(|h| h.join().ok()),
                )
            });

            if let Some(res) = tf_res {
                match res {
                    HttpFetchOutcome::Ok(bytes) if is_valid_image_bytes(&bytes) => {
                        icon_bytes = Some(bytes);
                    }
                    HttpFetchOutcome::Ok(_) | HttpFetchOutcome::NotFound => saw_not_found = true,
                    HttpFetchOutcome::TransportError => saw_transport_error = true,
                }
            }
            if let Some(res) = meta_res {
                match res {
                    HttpFetchOutcome::Ok(bytes) if bytes.len() > 10 && bytes[0] == b'{' => {
                        meta_json_bytes = Some(bytes);
                    }
                    HttpFetchOutcome::Ok(_) | HttpFetchOutcome::NotFound => saw_not_found = true,
                    HttpFetchOutcome::TransportError => saw_transport_error = true,
                }
            }

            // tinfoil.media 不可达时回退拉取 nlib 官方 icon
            if icon_bytes.is_none() {
                let nlib_icon_url = format!("https://api.nlib.cc/nx/{cand}/icon");
                match client.get(&nlib_icon_url, timeout_ms, MAX_IMAGE_BYTES) {
                    HttpFetchOutcome::Ok(bytes) if is_valid_image_bytes(&bytes) => {
                        icon_bytes = Some(bytes);
                    }
                    HttpFetchOutcome::Ok(_) | HttpFetchOutcome::NotFound => saw_not_found = true,
                    HttpFetchOutcome::TransportError => saw_transport_error = true,
                }
            }

            if icon_bytes.is_some() || meta_json_bytes.is_some() {
                hit_tid = Some(cand.clone());
                break;
            }
        }
    }

    let Some(hit_tid) = hit_tid else {
        // 仅在网络真实连通且服务端明确返回 404/无效内容时写入 10 分钟负缓存；
        // 断网、超时、代理失败或系统沙箱禁网（TransportError）绝不写负缓存
        if saw_not_found && !saw_transport_error {
            record_negative_cache(&primary_key);
        }
        return None;
    };
    clear_negative_cache(&primary_key);

    let mut result = SwitchOnlineMetadata {
        base_title_id: hit_tid.clone(),
        icon_bytes: icon_bytes.clone(),
        from_cache: false,
        is_complete: false,
        ..Default::default()
    };

    let mut screen_count = 0usize;
    if let Some(ref raw) = meta_json_bytes {
        screen_count = parse_nlib_metadata(raw, &mut result);
    }
    if let Some(ref ib) = icon_bytes {
        add_image_if_valid(&mut result.images, "cover.jpg", ib.clone());
    }

    if let Some(ref root) = cache_root {
        let dir = root.join(&hit_tid);
        if let Some(ref ib) = icon_bytes {
            let icon_fname = if ib.starts_with(b"\x89PNG") { "icon.png" } else { "icon.jpg" };
            if try_read_valid_image_file(&dir.join(icon_fname)).is_none() {
                let _ = save_file_atomically(&dir.join(icon_fname), ib);
            }
        }
        if let Some(ref raw) = meta_json_bytes {
            if !dir.join("meta.json").is_file() {
                let _ = save_file_atomically(&dir.join("meta.json"), raw);
            }
        }
    }

    if icon_only {
        return if result.icon_bytes.is_some() {
            Some(result)
        } else {
            cached
        };
    }

    // 第一阶段就绪：先回调通知宿主立刻渲染主封面与基础元数据
    on_partial(&result);

    // 第二阶段：并行续补横幅与最多 4 张官方 eShop 截图
    let existing_dir = find_cached_switch_dir(&hit_tid)
        .map(|(_, d)| d)
        .or_else(|| cache_root.as_ref().map(|r| r.join(&hit_tid)));

    let existing_banner = existing_dir
        .as_ref()
        .and_then(|d| try_read_valid_image_file(&d.join("banner.jpg")));

    let want_screens = screen_count.min(MAX_SCREENSHOTS);
    let mut existing_screens: Vec<Option<Vec<u8>>> = Vec::with_capacity(want_screens);
    for idx in 1..=want_screens {
        let hit = existing_dir
            .as_ref()
            .and_then(|d| try_read_valid_image_file(&d.join(format!("screen_{idx}.jpg"))));
        existing_screens.push(hit);
    }

    let (banner_res, screen_results) = std::thread::scope(|s| {
        let h_banner = if existing_banner.is_none() {
            let url = format!("https://api.nlib.cc/nx/{hit_tid}/banner");
            Some(s.spawn(move || client.get(&url, timeout_ms, MAX_IMAGE_BYTES).into_bytes()))
        } else {
            None
        };

        let mut h_screens = Vec::with_capacity(want_screens);
        for (i, existing) in existing_screens.iter().enumerate() {
            if existing.is_none() {
                let url = format!("https://api.nlib.cc/nx/{hit_tid}/screen/{}", i + 1);
                h_screens.push(Some(
                    s.spawn(move || client.get(&url, timeout_ms, MAX_IMAGE_BYTES).into_bytes()),
                ));
            } else {
                h_screens.push(None);
            }
        }

        let b = existing_banner.or_else(|| h_banner.and_then(|h| h.join().ok()).flatten());
        let mut sc_out = Vec::with_capacity(want_screens);
        for (i, h_opt) in h_screens.into_iter().enumerate() {
            let v = existing_screens[i]
                .clone()
                .or_else(|| h_opt.and_then(|h| h.join().ok()).flatten());
            sc_out.push(v);
        }
        (b, sc_out)
    });

    if let Some(banner_bytes) = banner_res.filter(|b| is_valid_image_bytes(b)) {
        add_image_if_valid(&mut result.images, "banner.jpg", banner_bytes.clone());
        if let Some(ref root) = cache_root {
            let target = root.join(&hit_tid).join("banner.jpg");
            if try_read_valid_image_file(&target).is_none() {
                let _ = save_file_atomically(&target, &banner_bytes);
            }
        }
    }

    for (i, sc_opt) in screen_results.into_iter().enumerate() {
        if let Some(sb) = sc_opt.filter(|b| is_valid_image_bytes(b)) {
            let fname = format!("screen_{}.jpg", i + 1);
            add_image_if_valid(&mut result.images, &fname, sb.clone());
            if let Some(ref root) = cache_root {
                let target = root.join(&hit_tid).join(&fname);
                if try_read_valid_image_file(&target).is_none() {
                    let _ = save_file_atomically(&target, &sb);
                }
            }
        }
    }

    // 仅当至少成功拿到封面或元数据时才写入 .complete 完成标记
    if let Some(ref root) = cache_root {
        let _ = save_file_atomically(&root.join(&hit_tid).join(".complete"), b"1");
    }
    result.is_complete = true;
    Some(result)
}

/// 使用默认跨平台传输客户端（宿主原生 HTTP 回调或 `curl`）拉取完整 Switch 元数据与图集
pub fn fetch_switch_metadata(title_id: &str) -> Option<SwitchOnlineMetadata> {
    let client = DefaultSwitchHttpClient;
    fetch_switch_metadata_with_client(title_id, &client, false, DEFAULT_HTTP_TIMEOUT_MS, |_| {})
}

/// 使用默认传输客户端拉取完整 Switch 元数据，并通过 `on_partial` 支持分段渐进推送
pub fn fetch_switch_metadata_progressive<F>(
    title_id: &str,
    on_partial: F,
) -> Option<SwitchOnlineMetadata>
where
    F: FnMut(&SwitchOnlineMetadata),
{
    let client = DefaultSwitchHttpClient;
    fetch_switch_metadata_with_client(title_id, &client, false, DEFAULT_HTTP_TIMEOUT_MS, on_partial)
}

/// 为指定本地 `.nsp` / `.xci` 路径极速补齐并缓存主封面（供缩略图扩展调用，带短超时与负缓存保护）
pub fn ensure_switch_icon_cached_for_path(path: &Path) -> Option<Vec<u8>> {
    let tid = extract_switch_title_id_from_path(path)?;
    if let Some(cached) = load_cached_switch_icon_bytes(&tid) {
        return Some(cached);
    }
    let client = DefaultSwitchHttpClient;
    let meta = fetch_switch_metadata_with_client(
        &tid,
        &client,
        true,
        THUMBNAIL_HTTP_TIMEOUT_MS,
        |_| {},
    )?;
    meta.icon_bytes
}

/// 为指定本地 `.nsp` / `.xci` 路径确保完整元数据与图集已落盘（供 Quick Look 静态预览扩展在渲染前调用）
pub fn ensure_switch_full_cache_for_path(path: &Path, timeout_ms: u64) -> bool {
    let Some(tid) = extract_switch_title_id_from_path(path) else {
        return false;
    };
    if is_switch_cache_complete(&tid) {
        return true;
    }
    let client = DefaultSwitchHttpClient;
    fetch_switch_metadata_with_client(&tid, &client, false, timeout_ms, |_| {}).is_some()
}

/// 递归扫描目录内的 `.nsp` / `.xci` 并并发批量预缓存官方封面与图集（4 线程限流）
pub fn precache_switch_directory(dir: &Path) -> PrecacheReport {
    let client = DefaultSwitchHttpClient;
    precache_switch_directory_with_client(dir, &client)
}

/// 使用指定 HTTP 客户端批量预缓存目录（便于单元测试）
pub fn precache_switch_directory_with_client<C: SwitchHttpClient>(
    dir: &Path,
    client: &C,
) -> PrecacheReport {
    let mut files = Vec::new();
    collect_switch_files(dir, 0, &mut files);
    let total_files = files.len();
    if total_files == 0 {
        return PrecacheReport::default();
    }

    // 先去重 Title ID，避免本体/补丁/DLC 重复拉取同一游戏
    let mut unique_tids: Vec<String> = Vec::new();
    for f in &files {
        if let Some(tid) = extract_switch_title_id_from_path(f) {
            if is_switch_title_id(&tid) {
                let key = switch_base_title_id_candidates(&tid)
                    .into_iter()
                    .next()
                    .unwrap_or(tid);
                if !unique_tids.iter().any(|x| x == &key) {
                    unique_tids.push(key);
                }
            }
        }
    }

    let matched_titles = unique_tids.len();
    if matched_titles == 0 {
        return PrecacheReport {
            total_files,
            matched_titles: 0,
            cached_count: 0,
        };
    }

    let cursor = AtomicU64::new(0);
    let cached = AtomicU64::new(0);
    let worker_count = matched_titles.min(4);

    std::thread::scope(|s| {
        for _ in 0..worker_count {
            s.spawn(|| loop {
                let idx = cursor.fetch_add(1, Ordering::Relaxed) as usize;
                if idx >= unique_tids.len() {
                    break;
                }
                if let Some(meta) = fetch_switch_metadata_with_client(
                    &unique_tids[idx],
                    client,
                    false,
                    DEFAULT_HTTP_TIMEOUT_MS,
                    |_| {},
                ) {
                    if meta.icon_bytes.is_some() || meta.name.is_some() {
                        cached.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });

    PrecacheReport {
        total_files,
        matched_titles,
        cached_count: cached.load(Ordering::Relaxed) as usize,
    }
}

fn collect_switch_files(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    if depth > 8 || out.len() >= 2000 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_switch_files(&p, depth + 1, out);
        } else if p.is_file() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            if ext == "nsp" || ext == "xci" {
                out.push(p);
            }
        }
    }
}

/// 校验字节流是否为合法 JPEG 或 PNG 图片（防误缓存 404/Cloudflare HTML 错误页）
pub fn is_valid_image_bytes(data: &[u8]) -> bool {
    if data.len() < 128 {
        return false;
    }
    (data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF)
        || (data[0] == 0x89 && data[1] == 0x50 && data[2] == 0x4E && data[3] == 0x47)
}

fn try_read_valid_image_file(path: &Path) -> Option<Vec<u8>> {
    let bytes = fs::read(path).ok()?;
    if is_valid_image_bytes(&bytes) {
        Some(bytes)
    } else {
        None
    }
}

/// 零依赖读取 JPEG / PNG 图片宽高（避免完整像素解码）
pub fn read_image_dimensions(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 24 {
        return None;
    }
    if data.starts_with(b"\x89PNG") {
        let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
        let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
        return (w > 0 && h > 0).then_some((w, h));
    }
    if data[0] == 0xFF && data[1] == 0xD8 {
        let mut i = 2usize;
        while i + 9 < data.len() {
            if data[i] != 0xFF {
                i += 1;
                continue;
            }
            while i < data.len() && data[i] == 0xFF {
                i += 1;
            }
            if i >= data.len() {
                break;
            }
            let marker = data[i];
            i += 1;
            if matches!(marker, 0xD8 | 0xD9 | 0x01 | 0xD0..=0xD7) {
                continue;
            }
            if i + 2 > data.len() {
                break;
            }
            let seg_len = u16::from_be_bytes([data[i], data[i + 1]]) as usize;
            if seg_len < 2 || i + seg_len > data.len() {
                break;
            }
            let is_sof = matches!(
                marker,
                0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
            );
            if is_sof && seg_len >= 7 {
                let h = u16::from_be_bytes([data[i + 3], data[i + 4]]) as u32;
                let w = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
                return (w > 0 && h > 0).then_some((w, h));
            }
            i += seg_len;
        }
    }
    None
}

fn add_image_if_valid(list: &mut Vec<SwitchCachedImage>, name: &str, bytes: Vec<u8>) {
    if !is_valid_image_bytes(&bytes) {
        return;
    }
    let is_png = bytes.starts_with(b"\x89PNG");
    let final_name = if is_png && name.ends_with(".jpg") {
        format!("{}.png", &name[..name.len() - 4])
    } else {
        name.to_string()
    };
    if list
        .iter()
        .any(|x| x.name.eq_ignore_ascii_case(&final_name))
    {
        return;
    }
    let (width, height) = read_image_dimensions(&bytes).unwrap_or((0, 0));
    let size_human = format_bytes(bytes.len() as u64);
    list.push(SwitchCachedImage {
        name: final_name,
        bytes,
        width,
        height,
        mime_type: if is_png { "image/png" } else { "image/jpeg" },
        size_human,
    });
}

fn bytes_to_data_url(bytes: &[u8]) -> String {
    let mime = if bytes.starts_with(b"\x89PNG") {
        "image/png"
    } else {
        "image/jpeg"
    };
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{b64}")
}

/// 解析 `api.nlib.cc/nx/<TID>` 返回的官方 JSON 元数据，并返回可用截图总数
pub fn parse_nlib_metadata(utf8_json: &[u8], target: &mut SwitchOnlineMetadata) -> usize {
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(utf8_json) else {
        return 0;
    };
    if let Some(s) = v.get("name").and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        target.name = Some(s.to_string());
    }
    if let Some(s) = v.get("publisher").and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        target.publisher = Some(s.to_string());
    }
    if let Some(s) = v.get("releaseDate").and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        target.release_date = Some(s.to_string());
    }
    if let Some(s) = v.get("intro").and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        target.intro = Some(s.to_string());
    }
    if let Some(s) = v.get("description").and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        target.description = Some(s.to_string());
    }
    if let Some(s) = v.get("nsuId").and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty()) {
        target.nsu_id = Some(s.to_string());
    }
    if let Some(p) = v.get("numberOfPlayers").and_then(|x| x.as_u64()).filter(|&n| n > 0) {
        target.players = Some(p);
    }
    if let Some(arr) = v.get("category").and_then(|x| x.as_array()) {
        for item in arr {
            if let Some(s) = item.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                if !target.categories.iter().any(|x| x == s) {
                    target.categories.push(s.to_string());
                }
            }
        }
    }
    if let Some(arr) = v.get("languages").and_then(|x| x.as_array()) {
        for item in arr {
            if let Some(s) = item.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                if !target.languages.iter().any(|x| x.eq_ignore_ascii_case(s)) {
                    target.languages.push(s.to_string());
                }
            }
        }
    }
    if let Some(sc_obj) = v.get("screens") {
        if let Some(cnt) = sc_obj.get("count").and_then(|x| x.as_u64()) {
            if cnt > 0 {
                return cnt as usize;
            }
        }
        if let Some(arr) = sc_obj.get("screenshots").and_then(|x| x.as_array()) {
            return arr.len();
        }
    }
    0
}

/// 通过唯一临时文件名 + 原子替换写入缓存文件，彻底避免多进程并发读写撕裂
pub fn save_file_atomically(target: &Path, data: &[u8]) -> Result<(), String> {
    if data.is_empty() {
        return Ok(());
    }
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("创建缓存目录失败: {e}"))?;

    let seq = TMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let fname = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("cache");
    let tmp = parent.join(format!(".{fname}.{}.{seq}.{nanos}.tmp", std::process::id()));

    let write_res = (|| -> std::io::Result<()> {
        let mut f = File::create(&tmp)?;
        f.write_all(data)?;
        f.flush()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写入临时缓存失败: {e}"));
    }

    if let Err(rename_err) = fs::rename(&tmp, target) {
        // Windows 覆盖已存在目标时 `rename` 可能失败，退化为拷贝覆盖并清理临时文件
        if fs::copy(&tmp, target).is_err() {
            let _ = fs::remove_file(&tmp);
            return Err(format!("原子落盘缓存失败: {rename_err}"));
        }
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

// ---------- 10 分钟 404 负缓存（进程内存 + 磁盘跨进程两级保护）----------

fn neg_cache_file(primary_tid: &str) -> Option<PathBuf> {
    Some(
        primary_switch_cache_dir()?
            .join(".neg")
            .join(format!("{primary_tid}.miss")),
    )
}

fn is_negative_cached(primary_tid: &str) -> bool {
    let mem = NEGATIVE_MEMORY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = mem.lock() {
        if let Some(&failed_at) = guard.get(primary_tid) {
            if failed_at.elapsed() < NEGATIVE_CACHE_TTL {
                return true;
            }
            guard.remove(primary_tid);
        }
    }

    if let Some(p) = neg_cache_file(primary_tid) {
        if let Ok(txt) = fs::read_to_string(&p) {
            if let Ok(ts) = txt.trim().parse::<u64>() {
                let now = now_unix_secs();
                if now.saturating_sub(ts) < NEGATIVE_CACHE_TTL.as_secs() {
                    return true;
                }
            }
            let _ = fs::remove_file(&p);
        }
    }
    false
}

fn record_negative_cache(primary_tid: &str) {
    let mem = NEGATIVE_MEMORY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = mem.lock() {
        guard.insert(primary_tid.to_string(), Instant::now());
    }
    if let Some(p) = neg_cache_file(primary_tid) {
        let ts = now_unix_secs().to_string();
        let _ = save_file_atomically(&p, ts.as_bytes());
    }
}

fn clear_negative_cache(primary_tid: &str) {
    let mem = NEGATIVE_MEMORY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = mem.lock() {
        guard.remove(primary_tid);
    }
    if let Some(p) = neg_cache_file(primary_tid) {
        let _ = fs::remove_file(&p);
    }
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// 构造一张最小合法 PNG 字节用于离线缓存单元测试
    fn make_test_png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([225, 29, 72, 255]));
        let mut cur = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut cur, image::ImageFormat::Png)
            .expect("编码测试 PNG 失败");
        cur.into_inner()
    }

    struct MockHttp {
        routes: HashMap<String, Vec<u8>>,
        transport_fail_prefix: Option<String>,
        hits: AtomicUsize,
    }

    impl SwitchHttpClient for MockHttp {
        fn get(&self, url: &str, _timeout_ms: u64, _max_bytes: usize) -> HttpFetchOutcome {
            self.hits.fetch_add(1, Ordering::SeqCst);
            if let Some(ref pref) = self.transport_fail_prefix {
                if url.contains(pref) {
                    return HttpFetchOutcome::TransportError;
                }
            }
            match self.routes.get(url) {
                Some(b) => HttpFetchOutcome::Ok(b.clone()),
                None => HttpFetchOutcome::NotFound,
            }
        }
    }

    #[test]
    fn test_switch_cache_two_stage_resume_and_offline_hit() {
        // 使用独立临时目录避免污染本机真实缓存
        let tmp_root = std::env::temp_dir().join(format!(
            "applook_switch_cache_test_{}_{}",
            std::process::id(),
            now_unix_secs()
        ));
        let _ = fs::remove_dir_all(&tmp_root);
        set_switch_cache_dir(tmp_root.clone());

        let tid_update = "0100DEADBEEF0800";
        let tid_base = "0100DEADBEEF0000";
        let icon_png = make_test_png(128, 128);
        let banner_png = make_test_png(256, 144);
        let screen_png = make_test_png(200, 112);
        let meta_json = br#"{"name":"The Legend of Zelda: Tears of the Kingdom","publisher":"Nintendo","releaseDate":"2023-05-12","category":["Adventure","Action"],"languages":["en","zh","ja"],"screens":{"count":1}}"#.to_vec();

        let mut routes = HashMap::new();
        routes.insert(format!("https://tinfoil.media/ti/{tid_base}/512/512/"), icon_png.clone());
        routes.insert(format!("https://api.nlib.cc/nx/{tid_base}"), meta_json);
        routes.insert(format!("https://api.nlib.cc/nx/{tid_base}/banner"), banner_png);
        routes.insert(format!("https://api.nlib.cc/nx/{tid_base}/screen/1"), screen_png);

        let mock = MockHttp {
            routes,
            transport_fail_prefix: Some("0100BBBBBBBBB000".to_string()),
            hits: AtomicUsize::new(0),
        };

        // 阶段 1：缩略图极速模式，仅拉取并落盘 icon（不写 .complete）
        let icon_meta = fetch_switch_metadata_with_client(tid_update, &mock, true, 2000, |_| {})
            .expect("缩略图阶段应成功拉取封面");
        assert_eq!(icon_meta.base_title_id, tid_base);
        assert!(icon_meta.icon_bytes.is_some());
        assert!(!is_switch_cache_complete(tid_update));
        assert!(load_cached_switch_icon_bytes(tid_update).is_some());
        let hits_after_stage1 = mock.hits.load(Ordering::SeqCst);
        assert_eq!(hits_after_stage1, 1);

        // 阶段 2：预览完整模式，应复用已有 icon，仅续补 meta + banner + screen_1 并写 .complete
        let mut partial_called = 0usize;
        let full = fetch_switch_metadata_with_client(tid_update, &mock, false, 2000, |p| {
            partial_called += 1;
            assert!(p.icon_bytes.is_some());
            assert_eq!(
                p.name.as_deref(),
                Some("The Legend of Zelda: Tears of the Kingdom")
            );
        })
        .expect("完整阶段应成功续补元数据与图集");
        assert_eq!(partial_called, 1);
        assert!(full.is_complete);
        assert_eq!(full.images.len(), 3); // cover + banner + screen_1
        assert!(is_switch_cache_complete(tid_update));
        let hits_after_stage2 = mock.hits.load(Ordering::SeqCst);
        assert_eq!(hits_after_stage2, 1 + 3); // meta + banner + screen_1，icon 未重复下载

        // 阶段 3：再次读取应 0 联网纯离线命中缓存
        let offline = fetch_switch_metadata_with_client(tid_update, &mock, false, 2000, |_| {})
            .expect("再次加载应直接命中本地完整缓存");
        assert!(offline.from_cache);
        assert!(offline.is_complete);
        assert_eq!(mock.hits.load(Ordering::SeqCst), hits_after_stage2);

        // 验证前端 JSON 载荷格式正确且全部为 data URL
        let payload = offline.to_frontend_payload();
        assert!(payload
            .icon_data_url
            .as_deref()
            .is_some_and(|u| u.starts_with("data:image/png;base64,")));
        assert_eq!(payload.images.len(), 3);

        // 阶段 4：验证未知 ID（服务端真实 404）触发负缓存，二次请求零网络访问；
        // 而传输层失败（断网/沙箱禁网）绝不写入负缓存，二次请求仍允许重试
        let unknown_tid = "0100AAAAAAAAA000";
        let before_unknown = mock.hits.load(Ordering::SeqCst);
        assert!(fetch_switch_metadata_with_client(unknown_tid, &mock, true, 1000, |_| {}).is_none());
        let after_unknown_first = mock.hits.load(Ordering::SeqCst);
        assert!(after_unknown_first > before_unknown);
        assert!(fetch_switch_metadata_with_client(unknown_tid, &mock, true, 1000, |_| {}).is_none());
        assert_eq!(mock.hits.load(Ordering::SeqCst), after_unknown_first);

        let transport_tid = "0100BBBBBBBBB000";
        let before_tr = mock.hits.load(Ordering::SeqCst);
        assert!(fetch_switch_metadata_with_client(transport_tid, &mock, true, 1000, |_| {}).is_none());
        let after_tr_first = mock.hits.load(Ordering::SeqCst);
        assert!(after_tr_first > before_tr);
        assert!(fetch_switch_metadata_with_client(transport_tid, &mock, true, 1000, |_| {}).is_none());
        assert!(mock.hits.load(Ordering::SeqCst) > after_tr_first);

        // 阶段 5：构造与 Zelda_TOTK_Switch.nsp 相同的合成 PFS0（文件名无 Title ID，仅含 meta.cnmt.xml）
        // 验证 extract_switch_title_id_from_path 与 extract_icon_png 均能精确命中本地缓存
        let xml = b"<ContentMeta><Type>Application</Type><Id>0x0100deadbeef0000</Id><Version>65536</Version><Content><Type>Control</Type><Id>abcdef0123456789abcdef0123456789</Id></Content></ContentMeta>";
        let fname = b"meta.cnmt.xml\0";
        let mut pfs0 = Vec::new();
        pfs0.extend_from_slice(b"PFS0");
        pfs0.extend_from_slice(&1u32.to_le_bytes());
        pfs0.extend_from_slice(&(fname.len() as u32).to_le_bytes());
        pfs0.extend_from_slice(&0u32.to_le_bytes());
        pfs0.extend_from_slice(&0u64.to_le_bytes());
        pfs0.extend_from_slice(&(xml.len() as u64).to_le_bytes());
        pfs0.extend_from_slice(&0u32.to_le_bytes());
        pfs0.extend_from_slice(&0u32.to_le_bytes());
        pfs0.extend_from_slice(fname);
        pfs0.extend_from_slice(xml);

        let sample_nsp = tmp_root.join("Zelda_No_Tid_In_Name.nsp");
        fs::write(&sample_nsp, &pfs0).expect("写入合成 NSP 失败");
        assert_eq!(
            crate::formats::game_switch::extract_switch_title_id_from_path(&sample_nsp).as_deref(),
            Some(tid_base)
        );
        let thumb_png = crate::extract_icon_png(&sample_nsp, 128)
            .expect("提取 NSP 图标不应报错")
            .expect("应通过 meta.cnmt.xml 命中本地 Switch 封面缓存");
        assert!(thumb_png.starts_with(b"\x89PNG"));

        let _ = fs::remove_dir_all(&tmp_root);
    }
}
