//! 跨平台零外部依赖通用 HTTPS GET 传输层抽象
//! - 支持各平台宿主通过 C FFI 注入原生 HTTP 传输（例如 macOS `URLSession`，自动遵循系统代理 / PAC / 钥匙串 CA）
//! - 未注册原生桥接时（Linux / CLI）自动回退系统 `curl`（自动遵循 `HTTPS_PROXY` / `ALL_PROXY`）
//! - 严格区分 `Ok`、`NotFound (404/410)` 与 `TransportError (断网/超时/沙箱拦截)`

use std::ffi::CString;
use std::os::raw::c_char;
use std::process::{Command, Stdio};
use std::sync::{OnceLock, RwLock};

/// 供宿主语言（如 macOS Swift `URLSession`）注册的 C ABI 同步 HTTP GET 回调
/// - `out_status`：写入 HTTP 状态码（如 200 / 404）；网络断开、超时或沙箱拦截时写 0
/// - 返回值：堆分配字节缓冲区指针（失败返回 NULL），调用后由配对的 `NativeHttpFreeFn` 释放
pub type NativeHttpGetFn = unsafe extern "C" fn(
    url_utf8: *const c_char,
    timeout_ms: u32,
    max_bytes: usize,
    out_len: *mut usize,
    out_status: *mut i32,
) -> *mut u8;

/// 释放由 `NativeHttpGetFn` 分配的字节缓冲区
pub type NativeHttpFreeFn = unsafe extern "C" fn(ptr: *mut u8, len: usize);

#[derive(Clone, Copy)]
struct NativeHttpBridge {
    get_fn: NativeHttpGetFn,
    free_fn: NativeHttpFreeFn,
}

static NATIVE_HTTP_BRIDGE: OnceLock<RwLock<Option<NativeHttpBridge>>> = OnceLock::new();

/// HTTP GET 拉取结果（严格区分服务端 404 与传输层/沙箱拦截失败）
#[derive(Debug, Clone)]
pub enum HttpFetchOutcome {
    Ok(Vec<u8>),
    NotFound,
    TransportError,
}

impl HttpFetchOutcome {
    pub fn into_bytes(self) -> Option<Vec<u8>> {
        match self {
            Self::Ok(b) => Some(b),
            _ => None,
        }
    }
}

/// 跨平台 HTTP GET 传输层抽象（同时服务 Switch 缓存、GitHub 更新检测与离线单元测试 Mock）
pub trait HttpClient: Sync {
    fn get(&self, url: &str, timeout_ms: u64, max_bytes: usize) -> HttpFetchOutcome;
}

/// 默认跨平台传输客户端：优先调用宿主注册的原生 HTTP 桥接，否则回退系统 `curl`
pub struct DefaultHttpClient;

impl HttpClient for DefaultHttpClient {
    fn get(&self, url: &str, timeout_ms: u64, max_bytes: usize) -> HttpFetchOutcome {
        if let Some(bridge) = get_native_http_bridge() {
            return invoke_native_http_get(bridge, url, timeout_ms, max_bytes);
        }
        curl_http_get(url, timeout_ms, max_bytes)
    }
}

/// 注册平台原生 HTTP GET 传输回调（例如 macOS Swift `URLSession`）
pub fn register_native_http_getter(get_fn: NativeHttpGetFn, free_fn: NativeHttpFreeFn) {
    let lock = NATIVE_HTTP_BRIDGE.get_or_init(|| RwLock::new(None));
    if let Ok(mut guard) = lock.write() {
        *guard = Some(NativeHttpBridge { get_fn, free_fn });
    }
}

fn get_native_http_bridge() -> Option<NativeHttpBridge> {
    let lock = NATIVE_HTTP_BRIDGE.get()?;
    lock.read().ok().and_then(|g| *g)
}

/// 通过宿主注册的 C 回调函数执行原生 HTTP GET
fn invoke_native_http_get(
    bridge: NativeHttpBridge,
    url: &str,
    timeout_ms: u64,
    max_bytes: usize,
) -> HttpFetchOutcome {
    let Ok(c_url) = CString::new(url) else {
        return HttpFetchOutcome::TransportError;
    };
    let mut out_len: usize = 0;
    let mut out_status: i32 = 0;
    let t_ms = timeout_ms.min(u32::MAX as u64) as u32;
    let ptr = unsafe {
        (bridge.get_fn)(
            c_url.as_ptr(),
            t_ms,
            max_bytes,
            &mut out_len,
            &mut out_status,
        )
    };
    if !ptr.is_null() && out_len > 0 && out_len <= max_bytes && (200..300).contains(&out_status) {
        let data = unsafe { std::slice::from_raw_parts(ptr, out_len).to_vec() };
        unsafe { (bridge.free_fn)(ptr, out_len) };
        return HttpFetchOutcome::Ok(data);
    }
    if !ptr.is_null() {
        unsafe { (bridge.free_fn)(ptr, out_len) };
    }
    if out_status == 404 || out_status == 410 {
        HttpFetchOutcome::NotFound
    } else {
        HttpFetchOutcome::TransportError
    }
}

/// 使用系统 `curl` 执行 HTTPS GET（Linux / CLI 零依赖兜底，自动遵循环境代理与系统 CA）
fn curl_http_get(url: &str, timeout_ms: u64, max_bytes: usize) -> HttpFetchOutcome {
    let secs = format!("{:.1}", (timeout_ms.max(500) as f64) / 1000.0);
    let max_sz = max_bytes.to_string();
    let ua = format!("AppLook/{}", env!("CARGO_PKG_VERSION"));
    let mut args = vec![
        "-sSL".to_string(),
        "--max-time".to_string(),
        secs,
        "--connect-timeout".to_string(),
        "4".to_string(),
        "--max-filesize".to_string(),
        max_sz,
        "-A".to_string(),
        ua,
    ];
    // 请求 GitHub API 时自动附加标准 JSON 版本头
    if url.contains("api.github.com/") {
        args.push("-H".to_string());
        args.push("Accept: application/vnd.github+json".to_string());
        args.push("-H".to_string());
        args.push("X-GitHub-Api-Version: 2022-11-28".to_string());
    }
    args.push("-w".to_string());
    args.push("\n%{http_code}".to_string());
    args.push(url.to_string());

    let Ok(out) = Command::new("curl")
        .args(&args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return HttpFetchOutcome::TransportError;
    };
    if !out.status.success() || out.stdout.len() < 4 {
        return HttpFetchOutcome::TransportError;
    }
    let Some(nl_pos) = out.stdout.iter().rposition(|&b| b == b'\n') else {
        return HttpFetchOutcome::TransportError;
    };
    let status_str = std::str::from_utf8(&out.stdout[nl_pos + 1..])
        .unwrap_or("")
        .trim();
    let status: i32 = status_str.parse().unwrap_or(0);
    let body = &out.stdout[..nl_pos];
    if (200..300).contains(&status) && !body.is_empty() && body.len() <= max_bytes {
        HttpFetchOutcome::Ok(body.to_vec())
    } else if status == 404 || status == 410 {
        HttpFetchOutcome::NotFound
    } else {
        HttpFetchOutcome::TransportError
    }
}
