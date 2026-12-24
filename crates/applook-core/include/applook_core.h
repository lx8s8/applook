#ifndef APPLOOK_CORE_H
#define APPLOOK_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * 解析应用包并返回 UTF-8 JSON 字符串（包含完整元信息与 base64 PNG 图标）。
 * 失败时返回 NULL；返回指针必须调用 applook_free_string 释放。
 */
char *applook_inspect_json(const char *path_utf8);

/**
 * 解析应用包并渲染为完整 HTML 文档（内置自适应深浅色 CSS，可选追加 custom_css_utf8）。
 * custom_css_utf8 可传 NULL；失败时返回 NULL；返回指针必须调用 applook_free_string 释放。
 */
char *applook_render_html(const char *path_utf8, const char *custom_css_utf8);

/**
 * 解析应用包并按指定语言（如 "en"、"zh-Hans"、"ja"，传 NULL 自动检测系统语言）渲染为本地化 HTML。
 */
char *applook_render_html_with_lang(
    const char *path_utf8,
    const char *custom_css_utf8,
    const char *lang_utf8
);

/**
 * 提取应用包图标并归一化为标准 PNG 字节（自动解码 iOS CgBI PNG、WebP、Adaptive Icon 兜底）。
 * 失败或无图标时返回 NULL 且 *out_len = 0；返回指针必须调用 applook_free_bytes 释放。
 */
uint8_t *applook_extract_icon_png(const char *path_utf8, uint32_t max_size, size_t *out_len);

/**
 * 解析应用包并按指定语言生成 Markdown 审计报告（需调用 applook_free_string 释放）。
 */
char *applook_render_markdown_with_lang(const char *path_utf8, const char *lang_utf8);

/**
 * 对比两个应用包并返回 UTF-8 JSON 差异报告（需调用 applook_free_string 释放）。
 */
char *applook_diff_json(const char *old_path_utf8, const char *new_path_utf8);

/**
 * 对比两个应用包并渲染为本地化 HTML 对比视图（需调用 applook_free_string 释放）。
 */
char *applook_diff_html_with_lang(
    const char *old_path_utf8,
    const char *new_path_utf8,
    const char *custom_css_utf8,
    const char *lang_utf8
);

/**
 * 判断路径扩展名是否属于 AppLook 支持的包格式（返回 1 表示支持，0 表示不支持）。
 */
int32_t applook_is_supported_path(const char *path_utf8);

/**
 * 释放由 applook_inspect_json / applook_render_html 返回的字符串。
 */
void applook_free_string(char *ptr);

/**
 * 释放由 applook_extract_icon_png 返回的字节缓冲区。
 */
void applook_free_bytes(uint8_t *ptr, size_t len);

#ifdef __cplusplus
}
#endif

#endif /* APPLOOK_CORE_H */
