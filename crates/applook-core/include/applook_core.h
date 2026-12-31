#ifndef APPLOOK_CORE_H
#define APPLOOK_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * 解析应用包并返回 UTF-8 JSON 字符串（包含完整元信息与 base64 PNG 图标）
 * 失败时返回 NULL；返回指针必须调用 applook_free_string 释放
 */
char *applook_inspect_json(const char *path_utf8);

/**
 * 解析应用包并渲染为完整 HTML 文档（内置自适应深浅色 CSS，可选追加 custom_css_utf8）
 * custom_css_utf8 可传 NULL；失败时返回 NULL；返回指针必须调用 applook_free_string 释放
 */
char *applook_render_html(const char *path_utf8, const char *custom_css_utf8);

/**
 * 解析应用包并按指定语言（如 "en"、"zh-Hans"、"ja"，传 NULL 自动检测系统语言）渲染为本地化 HTML
 */
char *applook_render_html_with_lang(
    const char *path_utf8,
    const char *custom_css_utf8,
    const char *lang_utf8
);

/**
 * 提取应用包图标并归一化为标准 PNG 字节（自动解码 iOS CgBI PNG、WebP、Adaptive Icon 兜底）
 * 失败或无图标时返回 NULL 且 *out_len = 0；返回指针必须调用 applook_free_bytes 释放
 */
uint8_t *applook_extract_icon_png(const char *path_utf8, uint32_t max_size, size_t *out_len);

/**
 * 解析应用包并按指定语言生成 Markdown 审计报告（需调用 applook_free_string 释放）
 */
char *applook_render_markdown_with_lang(const char *path_utf8, const char *lang_utf8);

/**
 * 对比两个应用包并返回 UTF-8 JSON 差异报告（需调用 applook_free_string 释放）
 */
char *applook_diff_json(const char *old_path_utf8, const char *new_path_utf8);

/**
 * 对比两个应用包并渲染为本地化 HTML 对比视图（需调用 applook_free_string 释放）
 */
char *applook_diff_html_with_lang(
    const char *old_path_utf8,
    const char *new_path_utf8,
    const char *custom_css_utf8,
    const char *lang_utf8
);

/**
 * 判断路径扩展名是否属于 AppLook 支持的包格式（返回 1 表示支持，0 表示不支持）
 */
int32_t applook_is_supported_path(const char *path_utf8);

/**
 * 结合文件头魔数识别包格式短徽章（如 "PS5" / "PS4" / "PS3" / "PKG" / "NSP" / "XCI" / "APK"）
 * 返回指针必须调用 applook_free_string 释放
 */
char *applook_detect_badge(const char *path_utf8);

/**
 * 根据应用包或游戏包元数据生成建议规范文件名（pattern_utf8 可传 NULL）
 * 返回指针必须调用 applook_free_string 释放
 */
char *applook_suggest_filename(const char *path_utf8, const char *pattern_utf8);

/**
 * 批量扫描目录内应用包/游戏包并生成重命名计划 JSON：{"items":[...],"error":null}
 * pattern_utf8 可传 NULL；返回指针必须调用 applook_free_string 释放
 */
char *applook_plan_batch_rename_json(
    const char *dir_utf8,
    int32_t recursive,
    const char *pattern_utf8
);

/**
 * 执行批量重命名计划 JSON 并可选写入回滚日志，返回 {"applied":N,"log_path":"...","error":null}
 * log_dir_utf8 可传 NULL；返回指针必须调用 applook_free_string 释放
 */
char *applook_apply_batch_rename_json(
    const char *plan_json_utf8,
    const char *log_dir_utf8
);

/**
 * 按回滚日志还原批量重命名结果（dry_run != 0 时仅预览），返回 {"items":[...],"error":null}
 * 返回指针必须调用 applook_free_string 释放
 */
char *applook_revert_rename_log_json(const char *log_path_utf8, int32_t dry_run);

/**
 * 提取 PS4/PS5 PKG 内指定条目的原始字节（需调用 applook_free_bytes 释放）
 */
uint8_t *applook_extract_game_entry(
    const char *path_utf8,
    const char *entry_path_utf8,
    size_t *out_len
);

/**
 * 批量导出 PS4/PS5 PKG 内置高清奖杯图标至目标目录，返回导出文件数量（失败返回 -1）
 */
int32_t applook_export_trophy_icons(const char *path_utf8, const char *out_dir_utf8);

/**
 * 平台原生 HTTP GET 回调函数类型（写入 out_len 与 out_status；断网/沙箱拦截时 out_status=0；失败返回 NULL）
 */
typedef uint8_t *(*applook_http_get_fn)(
    const char *url_utf8,
    uint32_t timeout_ms,
    size_t max_bytes,
    size_t *out_len,
    int32_t *out_status
);

/**
 * 释放由 applook_http_get_fn 返回的字节缓冲区
 */
typedef void (*applook_http_free_fn)(uint8_t *ptr, size_t len);

/**
 * Switch 封面/元数据第一阶段就绪回调类型（partial_json_utf8 仅在回调内有效）
 */
typedef void (*applook_switch_partial_cb)(const char *partial_json_utf8, void *user_data);

/**
 * 注入跨进程共享的 Switch 封面/元数据缓存根目录
 */
void applook_set_switch_cache_dir(const char *dir_utf8);

/**
 * 注册平台原生 HTTP GET 传输回调（例如 macOS Swift URLSession）
 */
void applook_register_http_getter(applook_http_get_fn get_fn, applook_http_free_fn free_fn);

/**
 * 拉取并持久化缓存 Switch 封面/横幅/截图/元数据，返回前端可用 JSON（需调用 applook_free_string 释放）
 */
char *applook_fetch_switch_meta_json(
    const char *title_id_utf8,
    int32_t icon_only,
    uint32_t timeout_ms,
    applook_switch_partial_cb partial_cb,
    void *user_data
);

/**
 * 针对指定 .nsp / .xci 文件按需补齐 Switch 本地缓存（返回 1 表示可用，0 表示未命中）
 */
int32_t applook_ensure_switch_cache_for_path(
    const char *path_utf8,
    int32_t icon_only,
    uint32_t timeout_ms
);

/**
 * 批量扫描目录预缓存 Switch 封面与图集，返回统计 JSON（需调用 applook_free_string 释放）
 */
char *applook_precache_switch_dir_json(const char *dir_utf8);

/**
 * 返回路径对应的统一缩略图角标样式 JSON：{"text":"PS5","rgb":1920728}（需调用 applook_free_string 释放）
 */
char *applook_detect_badge_style_json(const char *path_utf8);

/**
 * 提取并格式化游戏包单个条目的内联预览 JSON（图片 / JSON 美化 / 文本 / Hex Dump）
 */
char *applook_preview_game_entry_json(
    const char *path_utf8,
    const char *entry_path_utf8,
    const char *lang_utf8
);

/**
 * 批量导出游戏包全部媒体图集至目标目录，返回导出数量（失败返回 -1）
 */
int32_t applook_export_game_images(const char *path_utf8, const char *out_dir_utf8);

/**
 * 探测本机 Switch prod.keys 状态并返回 JSON（需调用 applook_free_string 释放）
 */
char *applook_prod_keys_status_json(void);

/**
 * 校验并原子导入用户选择的 Switch prod.keys，返回状态 JSON（需调用 applook_free_string 释放）
 */
char *applook_import_prod_keys_json(const char *src_path_utf8);

/**
 * 检查 GitHub Releases 最新版本并返回统一 JSON（repo_utf8 可传 NULL 使用默认仓库）
 */
char *applook_check_update_json(const char *current_version_utf8, const char *repo_utf8);

/**
 * 流式校验下载文件是否与 SHA256SUMS.txt 匹配，返回结果 JSON（需调用 applook_free_string 释放）
 */
char *applook_verify_file_sha256_sums(
    const char *file_path_utf8,
    const char *asset_name_utf8,
    const char *sums_text_utf8
);

/**
 * 返回权威跨平台支持格式清单 JSON 数组（lang_utf8 可传 NULL 自动检测）
 */
char *applook_supported_formats_json(const char *lang_utf8);

/**
 * 返回跨平台桌面壳层公共 14 语言词条 JSON 对象（lang_utf8 可传 NULL 自动检测）
 */
char *applook_shell_strings_json(const char *lang_utf8);

/**
 * 释放由 applook_inspect_json / applook_render_html 返回的字符串
 */
void applook_free_string(char *ptr);

/**
 * 释放由 applook_extract_icon_png 返回的字节缓冲区
 */
void applook_free_bytes(uint8_t *ptr, size_t len);

#ifdef __cplusplus
}
#endif

#endif /* APPLOOK_CORE_H */
