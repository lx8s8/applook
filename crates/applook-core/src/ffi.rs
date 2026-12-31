//! C ABI 导出层：同时供 macOS Swift (`staticlib`) 与 Windows C# P/Invoke (`cdylib`) 调用

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::ptr;

/// 解析应用包并返回 UTF-8 JSON 字符串（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证 `path_utf8` 为空指针或以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_inspect_json(path_utf8: *const c_char) -> *mut c_char {
    let Some(path) = cstr_to_str(path_utf8) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let info = crate::inspect_path(Path::new(path)).ok()?;
        serde_json::to_string(&info).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 解析应用包并渲染为 HTML 字符串（custom_css_utf8 可传 NULL；自动跟随系统语言；需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证非空参数指针均指向以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_render_html(
    path_utf8: *const c_char,
    custom_css_utf8: *const c_char,
) -> *mut c_char {
    applook_render_html_with_lang(path_utf8, custom_css_utf8, ptr::null())
}

/// 解析应用包并按指定 locale（如 "en"、"zh-Hans"、"ja"，传 NULL 自动检测）渲染为本地化 HTML
///
/// # Safety
/// 调用方须保证非空参数指针均指向以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_render_html_with_lang(
    path_utf8: *const c_char,
    custom_css_utf8: *const c_char,
    lang_utf8: *const c_char,
) -> *mut c_char {
    let Some(path) = cstr_to_str(path_utf8) else {
        return ptr::null_mut();
    };
    let custom_css = cstr_to_str(custom_css_utf8);
    let lang = cstr_to_str(lang_utf8);
    let result = std::panic::catch_unwind(|| {
        crate::render_html_for_path_with_lang(Path::new(path), custom_css, lang).ok()
    });
    match result {
        Ok(Some(html)) => string_to_c(html),
        _ => ptr::null_mut(),
    }
}

/// 提取归一化后的标准 PNG 图标字节（需调用 `applook_free_bytes` 释放）
///
/// # Safety
/// 调用方须保证 `path_utf8` 为有效 C 字符串，且非空 `out_len` 指向可写内存
#[no_mangle]
pub unsafe extern "C" fn applook_extract_icon_png(
    path_utf8: *const c_char,
    max_size: u32,
    out_len: *mut usize,
) -> *mut u8 {
    if !out_len.is_null() {
        *out_len = 0;
    }
    let Some(path) = cstr_to_str(path_utf8) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        crate::extract_icon_png(Path::new(path), max_size).ok().flatten()
    });
    match result {
        Ok(Some(mut bytes)) if !bytes.is_empty() => {
            bytes.shrink_to_fit();
            let len = bytes.len();
            let ptr = bytes.as_mut_ptr();
            std::mem::forget(bytes);
            if !out_len.is_null() {
                *out_len = len;
            }
            ptr
        }
        _ => ptr::null_mut(),
    }
}

/// 解析应用包并按指定语言生成 Markdown 审计报告（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证非空参数指针均指向以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_render_markdown_with_lang(
    path_utf8: *const c_char,
    lang_utf8: *const c_char,
) -> *mut c_char {
    let Some(path) = cstr_to_str(path_utf8) else {
        return ptr::null_mut();
    };
    let lang = cstr_to_str(lang_utf8);
    let result = std::panic::catch_unwind(|| {
        crate::render_markdown_for_path_with_lang(Path::new(path), lang).ok()
    });
    match result {
        Ok(Some(md)) => string_to_c(md),
        _ => ptr::null_mut(),
    }
}

/// 对比两个应用包并返回 UTF-8 JSON 字符串（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证 `old_path_utf8` 与 `new_path_utf8` 为空指针或有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_diff_json(
    old_path_utf8: *const c_char,
    new_path_utf8: *const c_char,
) -> *mut c_char {
    let (Some(old_p), Some(new_p)) = (cstr_to_str(old_path_utf8), cstr_to_str(new_path_utf8)) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let d = crate::diff_paths(Path::new(old_p), Path::new(new_p)).ok()?;
        serde_json::to_string(&d).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 对比两个应用包并渲染为本地化 HTML 视图（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证所有非空参数指针均指向以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_diff_html_with_lang(
    old_path_utf8: *const c_char,
    new_path_utf8: *const c_char,
    custom_css_utf8: *const c_char,
    lang_utf8: *const c_char,
) -> *mut c_char {
    let (Some(old_p), Some(new_p)) = (cstr_to_str(old_path_utf8), cstr_to_str(new_path_utf8)) else {
        return ptr::null_mut();
    };
    let custom_css = cstr_to_str(custom_css_utf8);
    let lang = cstr_to_str(lang_utf8);
    let result = std::panic::catch_unwind(|| {
        crate::render_diff_html_for_paths_with_lang(
            Path::new(old_p),
            Path::new(new_p),
            custom_css,
            lang,
        )
        .ok()
    });
    match result {
        Ok(Some(html)) => string_to_c(html),
        _ => ptr::null_mut(),
    }
}

/// 判断路径是否属于支持的应用包类型（1 支持，0 不支持）
///
/// # Safety
/// 调用方须保证 `path_utf8` 为空指针或有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_is_supported_path(path_utf8: *const c_char) -> i32 {
    let Some(path) = cstr_to_str(path_utf8) else {
        return 0;
    };
    if crate::is_supported_path(Path::new(path)) {
        1
    } else {
        0
    }
}

/// 快速识别包格式徽章（对 `.pkg` 会通过文件头魔数精确返回 `"PS5"` / `"PS4"` / `"PS3"` / `"PKG"`）
///
/// # Safety
/// 调用方须保证 `path_utf8` 为空指针或有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_detect_badge(path_utf8: *const c_char) -> *mut c_char {
    let Some(path) = cstr_to_str(path_utf8) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let kind = crate::formats::detect_kind(Path::new(path))?;
        Some(kind.badge().to_string())
    });
    match result {
        Ok(Some(badge)) => string_to_c(badge),
        _ => ptr::null_mut(),
    }
}

/// 按模板生成应用包或游戏包的规范建议文件名（pattern_utf8 可传 NULL 使用默认格式）
///
/// # Safety
/// 调用方须保证非空参数指针均指向以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_suggest_filename(
    path_utf8: *const c_char,
    pattern_utf8: *const c_char,
) -> *mut c_char {
    let Some(path) = cstr_to_str(path_utf8) else {
        return ptr::null_mut();
    };
    let pattern = cstr_to_str(pattern_utf8);
    let result = std::panic::catch_unwind(|| {
        let info = crate::inspect_path(Path::new(path)).ok()?;
        crate::rename::format_package_filename(&info, pattern)
    });
    match result {
        Ok(Some(name)) => string_to_c(name),
        _ => ptr::null_mut(),
    }
}

/// 扫描目录并生成批量重命名计划 JSON：`{"items":[...],"error":null}`（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证非空参数指针均指向以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_plan_batch_rename_json(
    dir_utf8: *const c_char,
    recursive: i32,
    pattern_utf8: *const c_char,
) -> *mut c_char {
    let Some(dir) = cstr_to_str(dir_utf8) else {
        return ptr::null_mut();
    };
    let pattern = cstr_to_str(pattern_utf8);
    let result = std::panic::catch_unwind(|| {
        let payload = match crate::rename::plan_batch_rename(Path::new(dir), recursive != 0, pattern) {
            Ok(items) => serde_json::json!({ "items": items, "error": serde_json::Value::Null }),
            Err(err) => serde_json::json!({ "items": [], "error": err }),
        };
        serde_json::to_string(&payload).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 执行批量重命名计划并可选写入回滚日志，返回 JSON：`{"applied":N,"log_path":"...","error":null}`
///
/// # Safety
/// 调用方须保证非空参数指针均指向以 NUL 结尾的有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_apply_batch_rename_json(
    plan_json_utf8: *const c_char,
    log_dir_utf8: *const c_char,
) -> *mut c_char {
    let Some(plan_json) = cstr_to_str(plan_json_utf8) else {
        return ptr::null_mut();
    };
    let log_dir = cstr_to_str(log_dir_utf8)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Path::new);
    let result = std::panic::catch_unwind(|| {
        let payload = match serde_json::from_str::<Vec<crate::rename::RenamePlanItem>>(plan_json) {
            Ok(items) => match crate::rename::apply_rename_plan(&items, log_dir) {
                Ok((applied, log_path)) => serde_json::json!({
                    "applied": applied,
                    "log_path": log_path.map(|p| p.display().to_string()),
                    "error": serde_json::Value::Null,
                }),
                Err(err) => serde_json::json!({
                    "applied": 0,
                    "log_path": serde_json::Value::Null,
                    "error": err,
                }),
            },
            Err(err) => serde_json::json!({
                "applied": 0,
                "log_path": serde_json::Value::Null,
                "error": format!("计划 JSON 解析失败: {err}"),
            }),
        };
        serde_json::to_string(&payload).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 按回滚日志还原原始文件名（dry_run != 0 时仅预览），返回 JSON：`{"items":[...],"error":null}`
///
/// # Safety
/// 调用方须保证 `log_path_utf8` 为空指针或有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_revert_rename_log_json(
    log_path_utf8: *const c_char,
    dry_run: i32,
) -> *mut c_char {
    let Some(log_path) = cstr_to_str(log_path_utf8) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let payload = match crate::rename::revert_rename_log(Path::new(log_path), dry_run != 0) {
            Ok(items) => serde_json::json!({ "items": items, "error": serde_json::Value::Null }),
            Err(err) => serde_json::json!({ "items": [], "error": err }),
        };
        serde_json::to_string(&payload).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 提取游戏包内指定条目的原始字节（支持 PS4/PS5 PKG、Switch NSP/XCI 与解包目录；需调用 `applook_free_bytes` 释放）
///
/// # Safety
/// 调用方须保证 `path_utf8` 与 `entry_path_utf8` 为有效 C 字符串，且非空 `out_len` 指向可写内存
#[no_mangle]
pub unsafe extern "C" fn applook_extract_game_entry(
    path_utf8: *const c_char,
    entry_path_utf8: *const c_char,
    out_len: *mut usize,
) -> *mut u8 {
    if !out_len.is_null() {
        *out_len = 0;
    }
    let (Some(path), Some(entry)) = (cstr_to_str(path_utf8), cstr_to_str(entry_path_utf8)) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        crate::host_ops::extract_game_entry_bytes(Path::new(path), entry)
    });
    match result {
        Ok(Some(mut bytes)) if !bytes.is_empty() => {
            bytes.shrink_to_fit();
            let len = bytes.len();
            let ptr = bytes.as_mut_ptr();
            std::mem::forget(bytes);
            if !out_len.is_null() {
                *out_len = len;
            }
            ptr
        }
        _ => ptr::null_mut(),
    }
}

/// 批量导出 PS4/PS5 PKG 内的原始高清奖杯图标至目标目录，返回导出数量（失败返回 -1）
///
/// # Safety
/// 调用方须保证 `path_utf8` 与 `out_dir_utf8` 为有效 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_export_trophy_icons(
    path_utf8: *const c_char,
    out_dir_utf8: *const c_char,
) -> i32 {
    let (Some(path), Some(out_dir)) = (cstr_to_str(path_utf8), cstr_to_str(out_dir_utf8)) else {
        return -1;
    };
    let result = std::panic::catch_unwind(|| {
        crate::formats::game_ps::export_ps_pkg_trophy_icons(Path::new(path), Path::new(out_dir))
    });
    match result {
        Ok(Ok(count)) => count as i32,
        _ => -1,
    }
}

/// 注入 Switch 封面/元数据缓存根目录（供 macOS 沙箱扩展或宿主统一指定共享目录）
///
/// # Safety
/// 调用方须保证 `dir_utf8` 为空指针或有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_set_switch_cache_dir(dir_utf8: *const c_char) {
    let Some(dir) = cstr_to_str(dir_utf8).map(str::trim).filter(|s| !s.is_empty()) else {
        return;
    };
    let _ = std::panic::catch_unwind(|| {
        crate::switch_cache::set_switch_cache_dir(PathBuf::from(dir));
    });
}

/// 注册平台原生 HTTP GET 传输回调函数（例如 macOS Swift `URLSession`），供 Switch 缓存引擎跨平台复用
///
/// # Safety
/// 调用方须保证传入函数指针在进程生命周期内有效且线程安全
#[no_mangle]
pub unsafe extern "C" fn applook_register_http_getter(
    get_fn: Option<crate::switch_cache::NativeHttpGetFn>,
    free_fn: Option<crate::switch_cache::NativeHttpFreeFn>,
) {
    if let (Some(g), Some(f)) = (get_fn, free_fn) {
        let _ = std::panic::catch_unwind(|| {
            crate::switch_cache::register_native_http_getter(g, f);
        });
    }
}

/// 第一阶段 Switch 封面/元数据就绪回调类型（UTF-8 JSON 字符串仅在回调期间有效）
pub type SwitchPartialCallbackFn =
    unsafe extern "C" fn(partial_json_utf8: *const c_char, user_data: *mut c_void);

/// 拉取并持久化缓存 Switch 官方封面/横幅/截图/元数据，返回前端 `window.__applookApplySwitchMeta` JSON
/// - `icon_only != 0`：仅拉取主封面（缩略图极速模式）
/// - `timeout_ms == 0`：使用默认超时
/// - `partial_cb`：可选分段回调，封面与元数据落盘后立即触发一次局部刷新
///
/// # Safety
/// 调用方须保证 `title_id_utf8` 为有效 C 字符串，`partial_cb` 与 `user_data` 在调用期间有效
#[no_mangle]
pub unsafe extern "C" fn applook_fetch_switch_meta_json(
    title_id_utf8: *const c_char,
    icon_only: i32,
    timeout_ms: u32,
    partial_cb: Option<SwitchPartialCallbackFn>,
    user_data: *mut c_void,
) -> *mut c_char {
    let Some(tid) = cstr_to_str(title_id_utf8) else {
        return ptr::null_mut();
    };
    let t_ms = if timeout_ms > 0 {
        timeout_ms as u64
    } else if icon_only != 0 {
        crate::switch_cache::THUMBNAIL_HTTP_TIMEOUT_MS
    } else {
        crate::switch_cache::DEFAULT_HTTP_TIMEOUT_MS
    };
    let ud_addr = user_data as usize;
    let result = std::panic::catch_unwind(|| {
        let client = crate::switch_cache::DefaultSwitchHttpClient;
        let meta = crate::switch_cache::fetch_switch_metadata_with_client(
            tid,
            &client,
            icon_only != 0,
            t_ms,
            |partial| {
                if let Some(cb) = partial_cb {
                    if let Ok(json) = serde_json::to_string(&partial.to_frontend_payload()) {
                        if let Ok(cstr) = CString::new(json.replace('\0', "")) {
                            unsafe { cb(cstr.as_ptr(), ud_addr as *mut c_void) };
                        }
                    }
                }
            },
        )?;
        serde_json::to_string(&meta.to_frontend_payload()).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 针对指定 `.nsp` / `.xci` 路径按需拉取并缓存 Switch 封面或完整图集（供 Quick Look 预览/缩略图扩展调用）
/// 返回 1 表示缓存可用，0 表示未命中或非 Switch 文件
///
/// # Safety
/// 调用方须保证 `path_utf8` 为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_ensure_switch_cache_for_path(
    path_utf8: *const c_char,
    icon_only: i32,
    timeout_ms: u32,
) -> i32 {
    let Some(path) = cstr_to_str(path_utf8) else {
        return 0;
    };
    let p = Path::new(path);
    let result = std::panic::catch_unwind(|| {
        if icon_only != 0 {
            let Some(tid) = crate::formats::game_switch::extract_switch_title_id_from_path(p) else {
                return false;
            };
            if crate::switch_cache::load_cached_switch_icon_bytes(&tid).is_some() {
                return true;
            }
            let t_ms = if timeout_ms > 0 {
                timeout_ms as u64
            } else {
                crate::switch_cache::THUMBNAIL_HTTP_TIMEOUT_MS
            };
            let client = crate::switch_cache::DefaultSwitchHttpClient;
            crate::switch_cache::fetch_switch_metadata_with_client(&tid, &client, true, t_ms, |_| {})
                .and_then(|m| m.icon_bytes)
                .is_some()
        } else {
            let t_ms = if timeout_ms > 0 {
                timeout_ms as u64
            } else {
                crate::switch_cache::DEFAULT_HTTP_TIMEOUT_MS
            };
            crate::switch_cache::ensure_switch_full_cache_for_path(p, t_ms)
        }
    });
    match result {
        Ok(true) => 1,
        _ => 0,
    }
}

/// 批量扫描目录内 Switch `.nsp` / `.xci` 并并发预缓存官方封面与图集，返回统计 JSON（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证 `dir_utf8` 为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_precache_switch_dir_json(dir_utf8: *const c_char) -> *mut c_char {
    let Some(dir) = cstr_to_str(dir_utf8) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let report = crate::switch_cache::precache_switch_directory(Path::new(dir));
        serde_json::to_string(&report).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 返回路径对应的统一缩略图角标样式 JSON：`{"text":"PS5","rgb":1920728}`（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证 `path_utf8` 为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_detect_badge_style_json(path_utf8: *const c_char) -> *mut c_char {
    let Some(path) = cstr_to_str(path_utf8) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let style = crate::thumb::badge_style_for_path(Path::new(path));
        serde_json::to_string(&style).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 提取并格式化游戏包单个条目的内联预览 JSON（图片 Data URL / JSON 美化 / 文本 / Hex Dump）
///
/// # Safety
/// 调用方须保证非空参数指针均为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_preview_game_entry_json(
    path_utf8: *const c_char,
    entry_path_utf8: *const c_char,
    lang_utf8: *const c_char,
) -> *mut c_char {
    let (Some(path), Some(entry)) = (cstr_to_str(path_utf8), cstr_to_str(entry_path_utf8)) else {
        return ptr::null_mut();
    };
    let lang = cstr_to_str(lang_utf8);
    let result = std::panic::catch_unwind(|| {
        let resolved = crate::i18n::Lang::resolve(lang);
        let payload = crate::host_ops::preview_game_entry(Path::new(path), entry, resolved);
        serde_json::to_string(&payload).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 批量导出游戏包全部媒体图集（含 Switch 本地缓存封面/横幅/截图）至目标目录，返回导出数量（失败返回 -1）
///
/// # Safety
/// 调用方须保证 `path_utf8` 与 `out_dir_utf8` 为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_export_game_images(
    path_utf8: *const c_char,
    out_dir_utf8: *const c_char,
) -> i32 {
    let (Some(path), Some(out_dir)) = (cstr_to_str(path_utf8), cstr_to_str(out_dir_utf8)) else {
        return -1;
    };
    let result = std::panic::catch_unwind(|| {
        crate::host_ops::export_game_images(Path::new(path), Path::new(out_dir))
    });
    match result {
        Ok(Ok(count)) => count as i32,
        _ => -1,
    }
}

/// 探测本机 Switch `prod.keys` 状态并返回 JSON（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 无输入指针参数，安全导出
#[no_mangle]
pub unsafe extern "C" fn applook_prod_keys_status_json() -> *mut c_char {
    let result = std::panic::catch_unwind(|| {
        let st = crate::formats::game_switch::prod_keys_status();
        serde_json::to_string(&st).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 校验并原子导入用户选择的 Switch `prod.keys` 至当前平台标准路径，返回结果 JSON（需调用 `applook_free_string` 释放）
///
/// # Safety
/// 调用方须保证 `src_path_utf8` 为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_import_prod_keys_json(src_path_utf8: *const c_char) -> *mut c_char {
    let Some(src) = cstr_to_str(src_path_utf8) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let payload = match crate::formats::game_switch::import_prod_keys(Path::new(src)) {
            Ok(st) => st,
            Err(err) => crate::formats::game_switch::ProdKeysStatus {
                found: false,
                path: None,
                default_path: crate::formats::game_switch::default_prod_keys_path()
                    .map(|p| p.display().to_string()),
                header_key_valid: false,
                app_key_count: 0,
                title_kek_count: 0,
                error: Some(err),
            },
        };
        serde_json::to_string(&payload).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 通过跨平台传输层检查 GitHub Releases 最新版本并返回统一 JSON（repo_utf8 可传 NULL 使用默认仓库）
///
/// # Safety
/// 调用方须保证非空参数指针均为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_check_update_json(
    current_version_utf8: *const c_char,
    repo_utf8: *const c_char,
) -> *mut c_char {
    let Some(cur_ver) = cstr_to_str(current_version_utf8) else {
        return ptr::null_mut();
    };
    let repo = cstr_to_str(repo_utf8);
    let result = std::panic::catch_unwind(|| {
        let res = crate::updater::check_latest_release(cur_ver, repo);
        serde_json::to_string(&res).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 流式校验本地下载资产文件是否与 `SHA256SUMS.txt` 匹配，返回 `{"ok":true,"sha256":"...","error":null}` JSON
///
/// # Safety
/// 调用方须保证所有参数指针均为有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_verify_file_sha256_sums(
    file_path_utf8: *const c_char,
    asset_name_utf8: *const c_char,
    sums_text_utf8: *const c_char,
) -> *mut c_char {
    let (Some(fp), Some(asset), Some(sums)) = (
        cstr_to_str(file_path_utf8),
        cstr_to_str(asset_name_utf8),
        cstr_to_str(sums_text_utf8),
    ) else {
        return ptr::null_mut();
    };
    let result = std::panic::catch_unwind(|| {
        let payload = match crate::updater::verify_file_against_sha256_sums(Path::new(fp), asset, sums) {
            Ok(hex) => serde_json::json!({ "ok": true, "sha256": hex, "error": serde_json::Value::Null }),
            Err(err) => serde_json::json!({ "ok": false, "sha256": serde_json::Value::Null, "error": err }),
        };
        serde_json::to_string(&payload).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 返回权威跨平台支持格式注册表 JSON 数组（lang_utf8 可传 NULL 自动检测系统语言）
///
/// # Safety
/// 调用方须保证 `lang_utf8` 为空指针或有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_supported_formats_json(lang_utf8: *const c_char) -> *mut c_char {
    let lang = cstr_to_str(lang_utf8);
    let result = std::panic::catch_unwind(|| {
        let resolved = crate::i18n::Lang::resolve(lang);
        let list = crate::formats::registry::supported_formats_for_lang(resolved);
        serde_json::to_string(&list).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 返回桌面壳层公共 14 语言词条 JSON 对象（lang_utf8 可传 NULL 自动检测系统语言）
///
/// # Safety
/// 调用方须保证 `lang_utf8` 为空指针或有效 UTF-8 C 字符串
#[no_mangle]
pub unsafe extern "C" fn applook_shell_strings_json(lang_utf8: *const c_char) -> *mut c_char {
    let lang = cstr_to_str(lang_utf8);
    let result = std::panic::catch_unwind(|| {
        let resolved = crate::i18n::Lang::resolve(lang);
        serde_json::to_string(resolved.shell_strings()).ok()
    });
    match result {
        Ok(Some(json)) => string_to_c(json),
        _ => ptr::null_mut(),
    }
}

/// 释放由 C API 返回的 UTF-8 字符串
///
/// # Safety
/// `ptr` 必须为空指针，或由本库 C API 返回且尚未释放的有效指针
#[no_mangle]
pub unsafe extern "C" fn applook_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}

/// 释放由 `applook_extract_icon_png` 返回的字节数组
///
/// # Safety
/// `ptr` 与 `len` 必须与 `applook_extract_icon_png` 返回值完全匹配且仅释放一次
#[no_mangle]
pub unsafe extern "C" fn applook_free_bytes(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        drop(Vec::from_raw_parts(ptr, len, len));
    }
}

unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    CStr::from_ptr(ptr).to_str().ok()
}

fn string_to_c(mut s: String) -> *mut c_char {
    // 清理内部可能存在的 NUL 字节防止 CString::new 失败
    if s.contains('\0') {
        s = s.replace('\0', "");
    }
    match CString::new(s) {
        Ok(cs) => cs.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}
