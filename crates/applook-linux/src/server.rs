//! Linux 本地回环轻量预览工作台（零 GTK/WebKit C 依赖，跨 X11/Wayland 与所有桌面环境）

use std::collections::HashMap;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// 预览工作台运行选项
pub struct PreviewOptions {
    pub lang: Option<String>,
    pub port: u16,
    pub open_window: bool,
    pub idle_timeout_secs: u64,
}

/// 工作台内部模式：单包目录轮播或双包 Diff 对比
enum WorkbenchMode {
    Single { items: Vec<PathBuf>, current: usize },
    Diff { old: PathBuf, new: PathBuf },
}

/// 跨请求共享的工作台会话状态
struct AppState {
    mode: WorkbenchMode,
    lang: Option<String>,
    custom_css: Option<String>,
    last_rename_log: Option<PathBuf>,
    last_activity: Instant,
}

/// 重命名请求 JSON 载荷
#[derive(Deserialize)]
struct RenameReq {
    index: usize,
    #[serde(default)]
    pattern: Option<String>,
    #[serde(default)]
    apply: bool,
}

/// 文件条目内联预览请求 JSON 载荷
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EntryPreviewReq {
    entry_path: String,
}

/// 重命名响应 JSON 载荷
#[derive(Serialize)]
struct RenameResp {
    ok: bool,
    old_name: String,
    new_name: String,
    changed: bool,
    applied: bool,
    can_undo: bool,
    message: String,
}

/// 通用接口响应 JSON 载荷
#[derive(Serialize)]
struct ApiResp {
    ok: bool,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    latest_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    release_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_update: Option<bool>,
}

/// 已启动的本地回环服务句柄（便于单元测试与主程序复用）
pub struct RunningServer {
    #[cfg(test)]
    pub port: u16,
    #[cfg(test)]
    pub token: String,
    pub url: String,
    shutdown: Arc<AtomicBool>,
    listen_port: u16,
    handle: Option<thread::JoinHandle<()>>,
}

impl RunningServer {
    /// 主动通知服务结束并回收后台线程
    #[cfg(test)]
    pub fn stop(mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(("127.0.0.1", self.listen_port));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }

    /// 阻塞等待直到服务因关闭请求或空闲超时退出
    pub fn wait(mut self) {
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(("127.0.0.1", self.listen_port));
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// 启动单包交互预览工作台（自动扫描同目录其余受支持包）
pub fn start_single_server(target: &Path, opts: &PreviewOptions) -> Result<RunningServer, String> {
    if !target.exists() {
        return Err(format!("文件或目录不存在: {}", target.display()));
    }
    if !applook_core::is_supported_path(target) {
        return Err(format!("不支持的文件格式: {}", target.display()));
    }
    let canonical = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let (items, current) = scan_sibling_packages(&canonical);
    let mode = WorkbenchMode::Single { items, current };
    spawn_http_server(mode, opts)
}

/// 启动双包 Diff 对比预览工作台
pub fn start_diff_server(
    old_path: &Path,
    new_path: &Path,
    opts: &PreviewOptions,
) -> Result<RunningServer, String> {
    if !old_path.exists() {
        return Err(format!("旧版本路径不存在: {}", old_path.display()));
    }
    if !new_path.exists() {
        return Err(format!("新版本路径不存在: {}", new_path.display()));
    }
    let old = fs::canonicalize(old_path).unwrap_or_else(|_| old_path.to_path_buf());
    let new = fs::canonicalize(new_path).unwrap_or_else(|_| new_path.to_path_buf());
    let mode = WorkbenchMode::Diff { old, new };
    spawn_http_server(mode, opts)
}

/// 绑定 `127.0.0.1` 随机/指定端口并启动多线程请求处理循环
fn spawn_http_server(mode: WorkbenchMode, opts: &PreviewOptions) -> Result<RunningServer, String> {
    let listener = TcpListener::bind(("127.0.0.1", opts.port))
        .map_err(|e| format!("无法监听本地回环端口: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("无法获取监听地址: {e}"))?
        .port();
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("设置非阻塞监听失败: {e}"))?;

    let token = generate_session_token();
    let url = format!("http://127.0.0.1:{port}/{token}/");
    let custom_css = load_user_custom_css();

    let state = Arc::new(Mutex::new(AppState {
        mode,
        lang: opts.lang.clone(),
        custom_css,
        last_rename_log: None,
        last_activity: Instant::now(),
    }));
    let shutdown = Arc::new(AtomicBool::new(false));
    let idle_secs = opts.idle_timeout_secs;

    let state_bg = Arc::clone(&state);
    let shutdown_bg = Arc::clone(&shutdown);
    let token_bg = token.clone();

    let handle = thread::spawn(move || {
        while !shutdown_bg.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _addr)) => {
                    let st = Arc::clone(&state_bg);
                    let sd = Arc::clone(&shutdown_bg);
                    let tk = token_bg.clone();
                    thread::spawn(move || {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                        let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
                        handle_connection(stream, port, &tk, &st, &sd);
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if idle_secs > 0 {
                        if let Ok(guard) = state_bg.lock() {
                            if guard.last_activity.elapsed() > Duration::from_secs(idle_secs) {
                                shutdown_bg.store(true, Ordering::Relaxed);
                                break;
                            }
                        }
                    }
                    thread::sleep(Duration::from_millis(40));
                }
                Err(_) => {
                    thread::sleep(Duration::from_millis(80));
                }
            }
        }
    });

    if opts.open_window {
        open_preview_window(&url);
    }

    Ok(RunningServer {
        #[cfg(test)]
        port,
        #[cfg(test)]
        token,
        url,
        shutdown,
        listen_port: port,
        handle: Some(handle),
    })
}

/// 扫描目标路径所在目录内所有受支持包，按文件名排序并定位当前索引
fn scan_sibling_packages(target: &Path) -> (Vec<PathBuf>, usize) {
    let mut items = Vec::new();
    if let Some(parent) = target.parent() {
        if let Ok(rd) = fs::read_dir(parent) {
            for entry in rd.flatten().take(1200) {
                let p = entry.path();
                if applook_core::is_supported_path(&p) {
                    items.push(fs::canonicalize(&p).unwrap_or(p));
                }
                if items.len() >= 500 {
                    break;
                }
            }
        }
    }
    if !items.iter().any(|p| p == target) {
        items.push(target.to_path_buf());
    }
    items.sort_by(|a, b| {
        let na = a
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let nb = b
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        na.cmp(&nb)
    });
    let idx = items.iter().position(|p| p == target).unwrap_or(0);
    (items, idx)
}

/// 读取用户自定义样式文件（`~/.config/applook/custom.css`）
fn load_user_custom_css() -> Option<String> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    let css_path = base.join("applook").join("custom.css");
    fs::read_to_string(css_path).ok().filter(|s| !s.trim().is_empty())
}

/// 生成 32 位十六进制随机路径令牌（优先读取 `/dev/urandom`）
fn generate_session_token() -> String {
    let mut buf = [0u8; 16];
    let ok = File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut buf))
        .is_ok();
    if !ok {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let pid = std::process::id() as u128;
        let mixed = nanos ^ (pid.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        buf.copy_from_slice(&mixed.to_le_bytes());
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

/// 优先以独立无地址栏应用窗口拉起预览页，不可用时回退系统默认打开器
pub fn open_preview_window(url: &str) {
    let chromium_bins = [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
        "brave-browser",
        "microsoft-edge",
        "microsoft-edge-stable",
        "vivaldi",
    ];
    for bin in chromium_bins {
        if command_exists(bin) {
            let launched = Command::new(bin)
                .arg(format!("--app={url}"))
                .arg("--window-size=920,620")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            if launched.is_ok() {
                return;
            }
        }
    }

    #[cfg(target_os = "macos")]
    let fallback = "open";
    #[cfg(not(target_os = "macos"))]
    let fallback = "xdg-open";

    let _ = Command::new(fallback)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// 检查 PATH 中是否存在指定可执行文件
fn command_exists(bin: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&paths).any(|dir| {
        let candidate = dir.join(bin);
        candidate.is_file()
    })
}

/// HTTP 请求解析结构
struct HttpRequest {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

/// 解析单条 HTTP/1.1 请求（限制请求体最大 256 KB）
fn read_http_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut request_line = String::new();
    let n = reader.read_line(&mut request_line).ok()?;
    if n == 0 {
        return None;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        let read_n = reader.read_line(&mut line).ok()?;
        if read_n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let content_len = headers
        .get("content-length")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    if content_len > 256 * 1024 {
        return None;
    }
    let mut body = vec![0u8; content_len];
    if content_len > 0 && reader.read_exact(&mut body).is_err() {
        return None;
    }

    let (path, query_str) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q),
        None => (target, ""),
    };
    let mut query = HashMap::new();
    for pair in query_str.split('&').filter(|s| !s.is_empty()) {
        if let Some((k, v)) = pair.split_once('=') {
            query.insert(k.to_string(), v.to_string());
        } else {
            query.insert(pair.to_string(), String::new());
        }
    }

    Some(HttpRequest {
        method,
        path,
        query,
        headers,
        body,
    })
}

/// 处理单次本地回环 HTTP 连接
fn handle_connection(
    mut stream: TcpStream,
    port: u16,
    token: &str,
    state: &Arc<Mutex<AppState>>,
    shutdown: &Arc<AtomicBool>,
) {
    let Some(req) = read_http_request(&mut stream) else {
        return;
    };

    if let Ok(mut guard) = state.lock() {
        guard.last_activity = Instant::now();
    }

    let prefix = format!("/{token}");
    let Some(rest) = req.path.strip_prefix(&prefix) else {
        write_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"Not Found", None);
        return;
    };

    // 写操作路由统一校验同源 Host 与 Origin，防止跨站请求伪造
    if req.method == "POST" && !is_loopback_origin(&req.headers, port) {
        write_response(&mut stream, "403 Forbidden", "text/plain; charset=utf-8", b"Forbidden", None);
        return;
    }

    match (req.method.as_str(), rest) {
        ("GET", "" | "/") => {
            let html = build_shell_html(token, state);
            write_response(&mut stream, "200 OK", "text/html; charset=utf-8", html.as_bytes(), None);
        }
        ("GET", "/preview") => {
            let idx = req.query.get("i").and_then(|s| s.parse::<usize>().ok());
            match render_active_preview_html(state, idx) {
                Ok(html) => write_response(
                    &mut stream,
                    "200 OK",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                    None,
                ),
                Err(err) => {
                    let body = format!(
                        "<!doctype html><meta charset=\"utf-8\"><body style=\"font-family:system-ui;padding:24px\"><h3>AppLook</h3><p>{}</p></body>",
                        escape_html(&err)
                    );
                    write_response(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/html; charset=utf-8",
                        body.as_bytes(),
                        None,
                    );
                }
            }
        }
        ("GET", "/export/icon") => {
            let idx = req.query.get("i").and_then(|s| s.parse::<usize>().ok());
            match export_active_icon(state, idx) {
                Ok((name, bytes)) => {
                    let disp = format!("attachment; filename=\"{}\"", sanitize_header_filename(&name));
                    write_response(&mut stream, "200 OK", "image/png", &bytes, Some(&disp));
                }
                Err(e) => write_response(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    e.as_bytes(),
                    None,
                ),
            }
        }
        ("GET", "/export/md") => {
            let idx = req.query.get("i").and_then(|s| s.parse::<usize>().ok());
            match export_active_markdown(state, idx) {
                Ok((name, md)) => {
                    let disp = format!("attachment; filename=\"{}\"", sanitize_header_filename(&name));
                    write_response(
                        &mut stream,
                        "200 OK",
                        "text/markdown; charset=utf-8",
                        md.as_bytes(),
                        Some(&disp),
                    );
                }
                Err(e) => write_response(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    e.as_bytes(),
                    None,
                ),
            }
        }
        ("GET", "/export/json") => {
            let idx = req.query.get("i").and_then(|s| s.parse::<usize>().ok());
            match export_active_json(state, idx) {
                Ok((name, json)) => {
                    let disp = format!("attachment; filename=\"{}\"", sanitize_header_filename(&name));
                    write_response(
                        &mut stream,
                        "200 OK",
                        "application/json; charset=utf-8",
                        json.as_bytes(),
                        Some(&disp),
                    );
                }
                Err(e) => write_response(
                    &mut stream,
                    "500 Internal Server Error",
                    "text/plain; charset=utf-8",
                    e.as_bytes(),
                    None,
                ),
            }
        }
        ("GET", "/api/check-update") => {
            let lang = state
                .lock()
                .ok()
                .map(|g| applook_core::i18n::Lang::resolve(g.lang.as_deref()))
                .unwrap_or_else(applook_core::i18n::Lang::detect_system);
            let resp = check_github_release(lang);
            let json = serde_json::to_vec(&resp).unwrap_or_else(|_| b"{}".to_vec());
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", &json, None);
        }
        ("GET", "/api/switch-meta") => {
            let tid = req.query.get("tid").map(String::as_str).unwrap_or("").trim();
            if tid.len() == 16 && tid.chars().all(|c| c.is_ascii_hexdigit()) {
                if let Some(meta) = applook_core::switch_cache::fetch_switch_metadata(tid) {
                    let payload = meta.to_frontend_payload();
                    let json = serde_json::to_vec(&payload).unwrap_or_else(|_| b"{}".to_vec());
                    write_response(&mut stream, "200 OK", "application/json; charset=utf-8", &json, None);
                } else {
                    write_response(&mut stream, "404 Not Found", "application/json; charset=utf-8", b"{}", None);
                }
            } else {
                write_response(
                    &mut stream,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    b"{\"error\":\"invalid title id\"}",
                    None,
                );
            }
        }
        ("POST", "/api/entry-preview") => {
            let idx = req.query.get("i").and_then(|s| s.parse::<usize>().ok());
            match handle_entry_preview_api(&req.body, state, idx) {
                Ok(json) => write_response(&mut stream, "200 OK", "application/json; charset=utf-8", &json, None),
                Err(e) => write_response(&mut stream, "400 Bad Request", "text/plain; charset=utf-8", e.as_bytes(), None),
            }
        }
        ("GET", "/api/entry-download") => {
            let idx = req.query.get("i").and_then(|s| s.parse::<usize>().ok());
            let raw_entry = req.query.get("entry").map(String::as_str).unwrap_or("");
            let entry_path = crate::thumbnailer::percent_decode_to_string(raw_entry);
            match handle_entry_download_api(state, idx, &entry_path) {
                Ok((fname, bytes)) => {
                    let disp = format!("attachment; filename=\"{}\"", sanitize_header_filename(&fname));
                    write_response(&mut stream, "200 OK", "application/octet-stream", &bytes, Some(&disp));
                }
                Err(e) => write_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", e.as_bytes(), None),
            }
        }
        ("POST", "/api/rename") => {
            let resp = handle_rename_api(&req.body, state);
            let json = serde_json::to_vec(&resp).unwrap_or_else(|_| b"{}".to_vec());
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", &json, None);
        }
        ("POST", "/api/undo") => {
            let resp = handle_undo_api(state);
            let json = serde_json::to_vec(&resp).unwrap_or_else(|_| b"{}".to_vec());
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", &json, None);
        }
        ("POST", "/api/ping") => {
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", b"{\"ok\":true}", None);
        }
        ("POST", "/api/shutdown") => {
            shutdown.store(true, Ordering::Relaxed);
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", b"{\"ok\":true}", None);
        }
        _ => {
            write_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"Not Found", None);
        }
    }
}

/// 校验写请求来自当前监听的本地回环源
fn is_loopback_origin(headers: &HashMap<String, String>, port: u16) -> bool {
    let valid_hosts = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    if let Some(host) = headers.get("host") {
        if !valid_hosts.iter().any(|h| h.eq_ignore_ascii_case(host)) {
            return false;
        }
    }
    if let Some(origin) = headers.get("origin") {
        let valid_origins = [
            format!("http://127.0.0.1:{port}"),
            format!("http://localhost:{port}"),
        ];
        if !valid_origins.iter().any(|o| o.eq_ignore_ascii_case(origin)) {
            return false;
        }
    }
    true
}

/// 发送标准 HTTP/1.1 响应头与响应体
fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    disposition: Option<&str>,
) {
    let mut header = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Cache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Connection: close\r\n",
        body.len()
    );
    if let Some(d) = disposition {
        header.push_str(&format!("Content-Disposition: {d}\r\n"));
    }
    header.push_str("\r\n");
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

/// 渲染当前活动包（或双包 Diff）的原生本地化 HTML
fn render_active_preview_html(
    state: &Arc<Mutex<AppState>>,
    req_index: Option<usize>,
) -> Result<String, String> {
    let (target, diff_pair, lang, css) = {
        let mut guard = state.lock().map_err(|_| "会话状态锁异常".to_string())?;
        let lang = guard.lang.clone();
        let css = guard.custom_css.clone();
        match &mut guard.mode {
            WorkbenchMode::Single { items, current } => {
                if let Some(i) = req_index {
                    if i < items.len() {
                        *current = i;
                    }
                }
                let p = items
                    .get(*current)
                    .cloned()
                    .ok_or_else(|| "无可用预览文件".to_string())?;
                (Some(p), None, lang, css)
            }
            WorkbenchMode::Diff { old, new } => (None, Some((old.clone(), new.clone())), lang, css),
        }
    };

    if let Some(p) = target {
        applook_core::render_html_for_path_with_lang(&p, css.as_deref(), lang.as_deref())
    } else if let Some((old, new)) = diff_pair {
        applook_core::render_diff_html_for_paths_with_lang(&old, &new, css.as_deref(), lang.as_deref())
    } else {
        Err("无可用预览目标".to_string())
    }
}

/// 导出当前选中包的归一化 PNG 图标
fn export_active_icon(
    state: &Arc<Mutex<AppState>>,
    req_index: Option<usize>,
) -> Result<(String, Vec<u8>), String> {
    let path = resolve_single_path(state, req_index)?;
    let png = applook_core::extract_icon_png(&path, 512)?
        .ok_or_else(|| "当前应用包不包含可导出的图标".to_string())?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("applook");
    Ok((format!("{stem}_icon.png"), png))
}

/// 导出当前选中包的 Markdown 审计报告
fn export_active_markdown(
    state: &Arc<Mutex<AppState>>,
    req_index: Option<usize>,
) -> Result<(String, String), String> {
    let (path, lang) = {
        let guard = state.lock().map_err(|_| "会话状态锁异常".to_string())?;
        let p = match &guard.mode {
            WorkbenchMode::Single { items, current } => {
                let i = req_index.filter(|&v| v < items.len()).unwrap_or(*current);
                items.get(i).cloned().ok_or_else(|| "无可用文件".to_string())?
            }
            WorkbenchMode::Diff { new, .. } => new.clone(),
        };
        (p, guard.lang.clone())
    };
    let md = applook_core::render_markdown_for_path_with_lang(&path, lang.as_deref())?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("applook");
    Ok((format!("{stem}_report.md"), md))
}

/// 导出当前选中包（或 Diff）的结构化 JSON 数据
fn export_active_json(
    state: &Arc<Mutex<AppState>>,
    req_index: Option<usize>,
) -> Result<(String, String), String> {
    let mode_snapshot = {
        let guard = state.lock().map_err(|_| "会话状态锁异常".to_string())?;
        match &guard.mode {
            WorkbenchMode::Single { items, current } => {
                let i = req_index.filter(|&v| v < items.len()).unwrap_or(*current);
                Ok(items.get(i).cloned().ok_or_else(|| "无可用文件".to_string())?)
            }
            WorkbenchMode::Diff { old, new } => Err((old.clone(), new.clone())),
        }
    };
    match mode_snapshot {
        Ok(path) => {
            let info = applook_core::inspect_path(&path)?;
            let json = serde_json::to_string_pretty(&info)
                .map_err(|e| format!("序列化 JSON 失败: {e}"))?;
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("applook");
            Ok((format!("{stem}.json"), json))
        }
        Err((old, new)) => {
            let diff = applook_core::diff_paths(&old, &new)?;
            let json = serde_json::to_string_pretty(&diff)
                .map_err(|e| format!("序列化 Diff JSON 失败: {e}"))?;
            Ok(("applook_diff.json".to_string(), json))
        }
    }
}

/// 读取当前单包路径
fn resolve_single_path(
    state: &Arc<Mutex<AppState>>,
    req_index: Option<usize>,
) -> Result<PathBuf, String> {
    let guard = state.lock().map_err(|_| "会话状态锁异常".to_string())?;
    match &guard.mode {
        WorkbenchMode::Single { items, current } => {
            let i = req_index.filter(|&v| v < items.len()).unwrap_or(*current);
            items.get(i).cloned().ok_or_else(|| "无可用文件".to_string())
        }
        WorkbenchMode::Diff { new, .. } => Ok(new.clone()),
    }
}

/// 处理单包规范重命名预览与落盘请求
fn handle_rename_api(body: &[u8], state: &Arc<Mutex<AppState>>) -> RenameResp {
    let req: RenameReq = match serde_json::from_slice(body) {
        Ok(r) => r,
        Err(e) => {
            return RenameResp {
                ok: false,
                old_name: String::new(),
                new_name: String::new(),
                changed: false,
                applied: false,
                can_undo: false,
                message: format!("无效的请求参数: {e}"),
            };
        }
    };

    let target = match resolve_single_path(state, Some(req.index)) {
        Ok(p) => p,
        Err(e) => {
            return RenameResp {
                ok: false,
                old_name: String::new(),
                new_name: String::new(),
                changed: false,
                applied: false,
                can_undo: false,
                message: e,
            };
        }
    };

    let plan = match applook_core::rename::plan_single_rename(&target, req.pattern.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            return RenameResp {
                ok: false,
                old_name: file_name_string(&target),
                new_name: file_name_string(&target),
                changed: false,
                applied: false,
                can_undo: false,
                message: e,
            };
        }
    };

    let old_name = file_name_string(Path::new(&plan.old_path));
    let new_name = file_name_string(Path::new(&plan.new_path));

    if !req.apply || !plan.changed {
        let can_undo = state
            .lock()
            .ok()
            .and_then(|g| g.last_rename_log.as_ref().map(|p| p.exists()))
            .unwrap_or(false);
        return RenameResp {
            ok: true,
            old_name,
            new_name,
            changed: plan.changed,
            applied: false,
            can_undo,
            message: plan.note.unwrap_or_else(|| {
                if plan.changed {
                    "已生成重命名预览".to_string()
                } else {
                    "当前文件名无需修改".to_string()
                }
            }),
        };
    }

    let log_dir = applook_core::rename::default_history_dir();
    match applook_core::rename::apply_rename_plan(std::slice::from_ref(&plan), log_dir.as_deref()) {
        Ok((cnt, log_path)) => {
            if let Ok(mut guard) = state.lock() {
                if cnt > 0 {
                    if let WorkbenchMode::Single { items, .. } = &mut guard.mode {
                        if req.index < items.len() {
                            items[req.index] = PathBuf::from(&plan.new_path);
                        }
                    }
                }
                if let Some(lp) = log_path {
                    guard.last_rename_log = Some(lp);
                }
            }
            RenameResp {
                ok: true,
                old_name,
                new_name,
                changed: true,
                applied: cnt > 0,
                can_undo: true,
                message: if cnt > 0 {
                    "已重命名（可点击撤销还原）".to_string()
                } else {
                    "文件未发生变化".to_string()
                },
            }
        }
        Err(e) => RenameResp {
            ok: false,
            old_name,
            new_name,
            changed: true,
            applied: false,
            can_undo: false,
            message: e,
        },
    }
}

/// 处理一键撤销最近一次规范重命名请求
fn handle_undo_api(state: &Arc<Mutex<AppState>>) -> ApiResp {
    let log_path = {
        let Ok(guard) = state.lock() else {
            return ApiResp {
                ok: false,
                message: "会话状态锁异常".to_string(),
                latest_version: None,
                release_url: None,
                has_update: None,
            };
        };
        guard.last_rename_log.clone()
    };

    let Some(lp) = log_path else {
        return ApiResp {
            ok: false,
            message: "没有可撤销的重命名记录".to_string(),
            latest_version: None,
            release_url: None,
            has_update: None,
        };
    };

    match applook_core::rename::revert_rename_log(&lp, false) {
        Ok(items) => {
            let reverted = items.iter().filter(|it| it.changed).count();
            if let Ok(mut guard) = state.lock() {
                if let WorkbenchMode::Single {
                    items: list,
                    ..
                } = &mut guard.mode
                {
                    for it in &items {
                        if it.changed {
                            for p in list.iter_mut() {
                                if p.display().to_string() == it.old_path {
                                    *p = PathBuf::from(&it.new_path);
                                }
                            }
                        }
                    }
                }
                guard.last_rename_log = None;
            }
            ApiResp {
                ok: true,
                message: format!("已撤销 {reverted} 项重命名"),
                latest_version: None,
                release_url: None,
                has_update: None,
            }
        }
        Err(e) => ApiResp {
            ok: false,
            message: format!("撤销失败: {e}"),
            latest_version: None,
            release_url: None,
            has_update: None,
        },
    }
}

/// 统一调用 applook-core 引擎提取并格式化当前游戏包单个条目的内联预览 JSON
fn handle_entry_preview_api(
    body: &[u8],
    state: &Arc<Mutex<AppState>>,
    req_index: Option<usize>,
) -> Result<Vec<u8>, String> {
    let req: EntryPreviewReq =
        serde_json::from_slice(body).map_err(|e| format!("无效的预览参数: {e}"))?;
    let path = resolve_single_path(state, req_index)?;
    let lang = state
        .lock()
        .ok()
        .map(|g| applook_core::i18n::Lang::resolve(g.lang.as_deref()))
        .unwrap_or_else(applook_core::i18n::Lang::detect_system);
    let payload = applook_core::host_ops::preview_game_entry(&path, &req.entry_path, lang);
    serde_json::to_vec(&payload).map_err(|e| format!("序列化预览响应失败: {e}"))
}

/// 统一调用 applook-core 引擎提取当前游戏包内单个原始条目供下载
fn handle_entry_download_api(
    state: &Arc<Mutex<AppState>>,
    req_index: Option<usize>,
    entry_path: &str,
) -> Result<(String, Vec<u8>), String> {
    if entry_path.trim().is_empty() {
        return Err("缺少条目路径".to_string());
    }
    let path = resolve_single_path(state, req_index)?;
    let bytes = applook_core::host_ops::extract_game_entry_bytes(&path, entry_path)
        .ok_or_else(|| "该条目不可提取或已加密".to_string())?;
    let fname = Path::new(entry_path)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("entry.bin")
        .to_string();
    Ok((fname, bytes))
}

/// 委托跨平台 applook-core 更新引擎检测 GitHub Releases 最新版本
fn check_github_release(lang: applook_core::i18n::Lang) -> ApiResp {
    let current = env!("CARGO_PKG_VERSION");
    let sh = lang.shell_strings();
    let res = applook_core::updater::check_latest_release(current, None);
    if !res.ok {
        return ApiResp {
            ok: false,
            message: res
                .error
                .map(|e| format!("{}: {e}", sh.status_update_failed))
                .unwrap_or_else(|| sh.status_update_failed.to_string()),
            latest_version: None,
            release_url: res.html_url,
            has_update: None,
        };
    }
    let tag = res.tag.unwrap_or_default();
    let msg = if res.has_update {
        format!("{} {tag} (v{current})", sh.status_update_available)
    } else {
        format!("{} (v{current})", sh.status_up_to_date)
    };
    ApiResp {
        ok: true,
        message: msg,
        latest_version: Some(tag),
        release_url: res.html_url,
        has_update: Some(res.has_update),
    }
}

/// 语义化版本号对比（委托给 applook-core 统一实现，仅单元测试引用）
#[cfg(test)]
pub fn is_newer_version(remote: &str, local: &str) -> bool {
    applook_core::updater::is_newer_version(remote, local)
}

/// 构建带极简顶栏与双 iframe 无闪烁切换机制的工作台外壳 HTML
fn build_shell_html(token: &str, state: &Arc<Mutex<AppState>>) -> String {
    let (names, current, is_diff, lang, can_undo) = match state.lock() {
        Ok(guard) => {
            let lang = applook_core::i18n::Lang::resolve(guard.lang.as_deref());
            let can_undo = guard
                .last_rename_log
                .as_ref()
                .map(|p| p.exists())
                .unwrap_or(false);
            match &guard.mode {
                WorkbenchMode::Single { items, current } => {
                    let list: Vec<String> = items.iter().map(|p| file_name_string(p)).collect();
                    (list, *current, false, lang, can_undo)
                }
                WorkbenchMode::Diff { old, new } => {
                    let title = format!("{} ↔ {}", file_name_string(old), file_name_string(new));
                    (vec![title], 0, true, lang, false)
                }
            }
        }
        Err(_) => (vec!["AppLook".to_string()], 0, false, applook_core::i18n::Lang::En, false),
    };

    let is_zh = matches!(
        lang,
        applook_core::i18n::Lang::ZhHans | applook_core::i18n::Lang::ZhHant
    );
    let sh = lang.shell_strings();
    let t_prev = sh.btn_prev;
    let t_next = sh.btn_next;
    let t_rename = sh.btn_rename;
    let t_undo = sh.btn_undo;
    let t_icon = sh.btn_icon;
    let t_update = sh.btn_update;
    let t_about = sh.btn_about;
    let t_about_desc = sh.about_desc;
    let t_about_gh = sh.about_open_github;
    let t_close = sh.btn_close;
    let t_download = sh.link_download;
    let t_title = names.get(current).cloned().unwrap_or_else(|| "AppLook".to_string());
    let names_json = serde_json::to_string(&names).unwrap_or_else(|_| "[]".to_string());
    let ver = env!("CARGO_PKG_VERSION");

    format!(
        r#"<!doctype html>
<html lang="{html_lang}">
<head>
<meta charset="utf-8">
<meta name="color-scheme" content="light dark">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{page_title} — AppLook</title>
<style>
  :root {{
    --bar-bg: #f3f4f6;
    --bar-border: rgba(15, 23, 42, 0.10);
    --bar-fg: #0f172a;
    --bar-muted: #64748b;
    --btn-bg: rgba(15, 23, 42, 0.05);
    --btn-hover: rgba(15, 23, 42, 0.11);
    --accent: #2563eb;
    --page-bg: #ffffff;
  }}
  @media (prefers-color-scheme: dark) {{
    :root {{
      --bar-bg: #18181b;
      --bar-border: rgba(255, 255, 255, 0.10);
      --bar-fg: #f4f4f5;
      --bar-muted: #a1a1aa;
      --btn-bg: rgba(255, 255, 255, 0.07);
      --btn-hover: rgba(255, 255, 255, 0.14);
      --accent: #60a5fa;
      --page-bg: #0f1115;
    }}
  }}
  * {{ box-sizing: border-box; }}
  html, body {{
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--page-bg);
    color: var(--bar-fg);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "Noto Sans CJK SC", sans-serif;
  }}
  body {{
    display: flex;
    flex-direction: column;
  }}
  .topbar {{
    height: 40px;
    flex: 0 0 40px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 0 12px;
    background: var(--bar-bg);
    border-bottom: 1px solid var(--bar-border);
    user-select: none;
  }}
  .left, .right {{
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }}
  .brand {{
    font-weight: 700;
    font-size: 12.5px;
    letter-spacing: 0.01em;
    color: var(--accent);
    white-space: nowrap;
  }}
  .fname {{
    font-size: 12.5px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 340px;
  }}
  .counter {{
    font-size: 11.5px;
    color: var(--bar-muted);
    white-space: nowrap;
  }}
  .btn {{
    appearance: none;
    border: 1px solid var(--bar-border);
    background: var(--btn-bg);
    color: var(--bar-fg);
    border-radius: 6px;
    height: 26px;
    padding: 0 9px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    white-space: nowrap;
  }}
  .btn:hover {{ background: var(--btn-hover); }}
  .btn:disabled {{ opacity: 0.42; cursor: default; }}
  .btn-icon {{ padding: 0 7px; font-weight: 700; }}
  .hidden {{ display: none !important; }}
  .stage {{
    position: relative;
    flex: 1 1 auto;
    width: 100%;
    overflow: hidden;
    background: var(--page-bg);
  }}
  iframe.pane {{
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    background: transparent;
    visibility: hidden;
    pointer-events: none;
  }}
  iframe.pane.active {{
    visibility: visible;
    pointer-events: auto;
    z-index: 2;
  }}
  .toast {{
    position: fixed;
    right: 14px;
    bottom: 14px;
    z-index: 50;
    max-width: 380px;
    padding: 9px 13px;
    border-radius: 8px;
    font-size: 12.5px;
    background: rgba(15, 23, 42, 0.92);
    color: #f8fafc;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
    opacity: 0;
    transform: translateY(6px);
    transition: opacity 0.16s ease, transform 0.16s ease;
    pointer-events: none;
  }}
  .toast.show {{
    opacity: 1;
    transform: translateY(0);
    pointer-events: auto;
  }}
  .toast a {{ color: #93c5fd; margin-left: 6px; }}
  .about-backdrop {{
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgba(15, 23, 42, 0.45);
    display: none;
    align-items: center;
    justify-content: center;
  }}
  .about-backdrop.show {{ display: flex; }}
  .about-card {{
    width: 320px;
    padding: 22px 20px 18px;
    border-radius: 12px;
    background: var(--bar-bg);
    border: 1px solid var(--bar-border);
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.28);
    text-align: center;
  }}
  .about-card h3 {{ margin: 0 0 4px; font-size: 16px; }}
  .about-ver {{ font-size: 12px; color: var(--bar-muted); margin-bottom: 8px; }}
  .about-desc {{ font-size: 12.5px; color: var(--bar-muted); margin: 0 0 12px; }}
  .about-link {{
    display: inline-block;
    font-size: 12px;
    color: var(--accent);
    text-decoration: none;
    margin-bottom: 14px;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  }}
  .about-link:hover {{ text-decoration: underline; }}
  .about-actions {{ display: flex; justify-content: center; gap: 8px; }}
  .btn-primary {{ background: var(--accent); color: #fff; border-color: var(--accent); text-decoration: none; }}
  .btn-primary:hover {{ filter: brightness(0.92); background: var(--accent); }}
</style>
</head>
<body>
  <header class="topbar">
    <div class="left">
      <span class="brand">AppLook v{ver}</span>
      <button id="btnPrev" class="btn btn-icon{nav_hidden}" title="{t_prev}">‹</button>
      <button id="btnNext" class="btn btn-icon{nav_hidden}" title="{t_next}">›</button>
      <span id="fname" class="fname">{page_title}</span>
      <span id="counter" class="counter{nav_hidden}"></span>
    </div>
    <div class="right">
      <button id="btnRename" class="btn{single_hidden}">{t_rename}</button>
      <button id="btnUndo" class="btn{undo_hidden}">{t_undo}</button>
      <button id="btnIcon" class="btn{single_hidden}">{t_icon}</button>
      <button id="btnMd" class="btn">MD</button>
      <button id="btnJson" class="btn">JSON</button>
      <button id="btnUpdate" class="btn">{t_update}</button>
      <button id="btnAbout" class="btn">{t_about}</button>
    </div>
  </header>
  <main class="stage">
    <iframe id="paneA" class="pane active" src="/{token}/preview?i={current}"></iframe>
    <iframe id="paneB" class="pane"></iframe>
  </main>
  <div id="toast" class="toast"></div>
  <div id="aboutModal" class="about-backdrop">
    <div class="about-card">
      <h3>AppLook</h3>
      <div class="about-ver">v{ver} · MIT License</div>
      <p class="about-desc">{t_about_desc}</p>
      <a class="about-link" href="https://github.com/lx8s8/applook" target="_blank" rel="noopener">github.com/lx8s8/applook</a>
      <div class="about-actions">
        <a class="btn btn-primary" href="https://github.com/lx8s8/applook" target="_blank" rel="noopener">{t_about_gh}</a>
        <button id="btnAboutClose" class="btn">{t_close}</button>
      </div>
    </div>
  </div>
<script>
(() => {{
  const TOKEN = "{token}";
  const IS_DIFF = {is_diff_js};
  const IS_ZH = {is_zh_js};
  let names = {names_json};
  let idx = {current};
  let activePane = 0;
  let toastTimer = null;

  const panes = [document.getElementById("paneA"), document.getElementById("paneB")];
  const elName = document.getElementById("fname");
  const elCounter = document.getElementById("counter");
  const btnPrev = document.getElementById("btnPrev");
  const btnNext = document.getElementById("btnNext");
  const btnRename = document.getElementById("btnRename");
  const btnUndo = document.getElementById("btnUndo");
  const btnIcon = document.getElementById("btnIcon");
  const btnMd = document.getElementById("btnMd");
  const btnJson = document.getElementById("btnJson");
  const btnUpdate = document.getElementById("btnUpdate");
  const btnAbout = document.getElementById("btnAbout");
  const aboutModal = document.getElementById("aboutModal");
  const btnAboutClose = document.getElementById("btnAboutClose");
  const elToast = document.getElementById("toast");

  function showToast(html) {{
    elToast.innerHTML = html;
    elToast.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => elToast.classList.remove("show"), 4200);
  }}

  function syncHeader() {{
    const name = names[idx] || "AppLook";
    elName.textContent = name;
    elName.title = name;
    document.title = name + " — AppLook";
    if (!IS_DIFF && names.length > 1) {{
      elCounter.textContent = (idx + 1) + " / " + names.length;
      btnPrev.disabled = idx <= 0;
      btnNext.disabled = idx >= names.length - 1;
    }}
  }}

  // 双 iframe 离屏预加载，加载完毕后无缝交换层级消除白闪
  function loadIndex(nextIdx) {{
    if (IS_DIFF || nextIdx < 0 || nextIdx >= names.length) return;
    idx = nextIdx;
    syncHeader();
    const backIdx = 1 - activePane;
    const back = panes[backIdx];
    const front = panes[activePane];
    back.onload = () => {{
      back.classList.add("active");
      front.classList.remove("active");
      activePane = backIdx;
      back.onload = null;
    }};
    back.src = "/" + TOKEN + "/preview?i=" + idx + "&_t=" + Date.now();
  }}

  btnPrev.addEventListener("click", () => loadIndex(idx - 1));
  btnNext.addEventListener("click", () => loadIndex(idx + 1));

  document.addEventListener("keydown", (e) => {{
    if (e.target && (e.target.tagName === "INPUT" || e.target.tagName === "TEXTAREA")) return;
    if (!IS_DIFF && e.key === "ArrowLeft") {{
      e.preventDefault();
      loadIndex(idx - 1);
    }} else if (!IS_DIFF && e.key === "ArrowRight") {{
      e.preventDefault();
      loadIndex(idx + 1);
    }}
  }});

  btnIcon.addEventListener("click", () => {{
    window.location.href = "/" + TOKEN + "/export/icon?i=" + idx;
  }});
  btnMd.addEventListener("click", () => {{
    window.location.href = "/" + TOKEN + "/export/md?i=" + idx;
  }});
  btnJson.addEventListener("click", () => {{
    window.location.href = "/" + TOKEN + "/export/json?i=" + idx;
  }});

  btnRename.addEventListener("click", async () => {{
    try {{
      const previewRes = await fetch("/" + TOKEN + "/api/rename", {{
        method: "POST",
        headers: {{ "Content-Type": "application/json" }},
        body: JSON.stringify({{ index: idx, apply: false }})
      }});
      const p = await previewRes.json();
      if (!p.ok) {{ showToast(p.message); return; }}
      if (!p.changed) {{ showToast(p.message); return; }}
      const promptMsg = IS_ZH
        ? ("将重命名为：\n" + p.new_name + "\n\n确认修改？（可随时撤销）")
        : ("Rename to:\n" + p.new_name + "\n\nProceed? (Can be undone anytime)");
      if (!confirm(promptMsg)) return;
      const applyRes = await fetch("/" + TOKEN + "/api/rename", {{
        method: "POST",
        headers: {{ "Content-Type": "application/json" }},
        body: JSON.stringify({{ index: idx, apply: true }})
      }});
      const r = await applyRes.json();
      showToast(r.message);
      if (r.ok && r.applied) {{
        names[idx] = r.new_name;
        btnUndo.classList.remove("hidden");
        loadIndex(idx);
      }}
    }} catch (err) {{
      showToast(String(err));
    }}
  }});

  btnUndo.addEventListener("click", async () => {{
    try {{
      const res = await fetch("/" + TOKEN + "/api/undo", {{ method: "POST" }});
      const r = await res.json();
      showToast(r.message);
      if (r.ok) {{
        btnUndo.classList.add("hidden");
        window.location.reload();
      }}
    }} catch (err) {{
      showToast(String(err));
    }}
  }});

  btnUpdate.addEventListener("click", async () => {{
    btnUpdate.disabled = true;
    try {{
      const res = await fetch("/" + TOKEN + "/api/check-update");
      const r = await res.json();
      let html = r.message || "";
      if (r.has_update && r.release_url) {{
        html += ' <a href="' + r.release_url + '" target="_blank" rel="noopener">' + "{t_download}" + '</a>';
      }}
      showToast(html);
    }} catch (err) {{
      showToast(String(err));
    }} finally {{
      btnUpdate.disabled = false;
    }}
  }});

  btnAbout.addEventListener("click", () => {{
    aboutModal.classList.add("show");
  }});
  btnAboutClose.addEventListener("click", () => {{
    aboutModal.classList.remove("show");
  }});
  aboutModal.addEventListener("click", (e) => {{
    if (e.target === aboutModal) aboutModal.classList.remove("show");
  }});
  document.addEventListener("keydown", (e) => {{
    if (e.key === "Escape") aboutModal.classList.remove("show");
  }});

  // 定时心跳保活，页面关闭时通知本地回环服务优雅退出
  setInterval(() => {{
    fetch("/" + TOKEN + "/api/ping", {{ method: "POST" }}).catch(() => {{}});
  }}, 60000);
  window.addEventListener("beforeunload", () => {{
    if (navigator.sendBeacon) {{
      navigator.sendBeacon("/" + TOKEN + "/api/shutdown", "");
    }}
  }});

  syncHeader();
}})();
</script>
</body>
</html>"#,
        html_lang = sh.html_lang,
        page_title = escape_html(&t_title),
        nav_hidden = if is_diff || names.len() <= 1 { " hidden" } else { "" },
        single_hidden = if is_diff { " hidden" } else { "" },
        undo_hidden = if can_undo { "" } else { " hidden" },
        is_diff_js = if is_diff { "true" } else { "false" },
        is_zh_js = if is_zh { "true" } else { "false" },
    )
}

/// 获取路径末级文件名字符串
fn file_name_string(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// 基础 HTML 转义
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 清洗下载响应头文件名，移除可能导致头部注入的特殊字符
fn sanitize_header_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_compare() {
        assert!(is_newer_version("v0.5.0", "0.4.0"));
        assert!(is_newer_version("0.4.1", "0.4.0"));
        assert!(!is_newer_version("v0.4.0", "0.4.0"));
        assert!(!is_newer_version("v0.3.9", "0.4.0"));
    }

    #[test]
    fn test_http_server_shell_and_routes() {
        // 构造一个极简 PS4 PKG 测试样本，端到端验证本地回环工作台各 HTTP 路由
        let dir = std::env::temp_dir().join(format!("applook_linux_srv_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let sample = dir.join("sample_ps4.pkg");
        let mut raw = vec![0u8; 512];
        raw[0..4].copy_from_slice(b"\x7FCNT");
        raw[0x40..0x64].copy_from_slice(b"EP0001-CUSA12345_00-TESTGAME00000001");
        fs::write(&sample, raw).expect("写入测试样本失败");

        let opts = PreviewOptions {
            lang: Some("zh-Hans".to_string()),
            port: 0,
            open_window: false,
            idle_timeout_secs: 30,
        };
        let srv = start_single_server(&sample, &opts).expect("启动本地服务失败");

        let send = |req: &str| -> String {
            let mut s = TcpStream::connect(("127.0.0.1", srv.port)).expect("连接失败");
            s.write_all(req.as_bytes()).expect("发送请求失败");
            let mut resp = String::new();
            s.read_to_string(&mut resp).expect("读取响应失败");
            resp
        };

        // 1. 错误 token 必须返回 404
        let bad = send(&format!("GET /wrongtoken/ HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", srv.port));
        assert!(bad.starts_with("HTTP/1.1 404"));

        // 2. 正确 token 外壳页必须返回 200 且含双 iframe
        let shell = send(&format!("GET /{}/ HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", srv.token, srv.port));
        assert!(shell.starts_with("HTTP/1.1 200"));
        assert!(shell.contains("paneA") && shell.contains("paneB"));

        // 3. 预览正文接口返回核心库渲染 HTML
        let preview = send(&format!(
            "GET /{}/preview?i=0 HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n",
            srv.token, srv.port
        ));
        assert!(preview.starts_with("HTTP/1.1 200"));
        assert!(preview.contains("CUSA12345"));

        // 4. JSON 导出接口返回结构化数据
        let exported = send(&format!(
            "GET /{}/export/json?i=0 HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n",
            srv.token, srv.port
        ));
        assert!(exported.starts_with("HTTP/1.1 200"));
        assert!(exported.contains("\"title_id\": \"CUSA12345\""));

        // 5. 跨站 Origin 发起 POST 必须被 403 拒绝
        let csrf = send(&format!(
            "POST /{}/api/shutdown HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: https://evil.example\r\nContent-Length: 0\r\n\r\n",
            srv.token, srv.port
        ));
        assert!(csrf.starts_with("HTTP/1.1 403"));

        // 6. Switch 元数据缓存接口参数校验
        let bad_tid = send(&format!(
            "GET /{}/api/switch-meta?tid=not_a_tid HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n",
            srv.token, srv.port
        ));
        assert!(bad_tid.starts_with("HTTP/1.1 400"));

        // 7. 文件条目内联预览接口返回标准 JSON 载荷
        let prev_body = r#"{"entryPath":"nonexistent.bin"}"#;
        let entry_prev = send(&format!(
            "POST /{}/api/entry-preview HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: http://127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            srv.token, srv.port, srv.port, prev_body.len(), prev_body
        ));
        assert!(entry_prev.starts_with("HTTP/1.1 200"));
        assert!(entry_prev.contains("\"kind\":\"text\""));

        srv.stop();
        let _ = fs::remove_dir_all(&dir);
    }
}
