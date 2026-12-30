//! C ABI 导出层：同时供 macOS Swift (`staticlib`) 与 Windows C# P/Invoke (`cdylib`) 调用

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::Path;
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

/// 提取 PS4/PS5 PKG 内指定条目的原始字节（供按需原图导出与文件预览；需调用 `applook_free_bytes` 释放）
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
        crate::formats::game_ps::extract_ps_pkg_entry_bytes(Path::new(path), entry)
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
