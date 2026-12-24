import AppKit
import AppLookCoreFFI
import Foundation

/// Swift 侧对 Rust 核心库 (libapplook_core.a) 的轻量安全封装
enum AppLookBridge {
    /// 渲染应用包为完整本地化 HTML 字符串（默认自动透传 macOS 首选语言与可选自定义 CSS）
    static func renderHTML(
        for fileURL: URL,
        customCSS: String? = nil,
        locale: String? = L10n.preferredLocaleTag()
    ) -> String? {
        let path = fileURL.path
        let ptr: UnsafeMutablePointer<CChar>? = path.withCString { cPath in
            let invokeWithLang: (UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>? = { cCss in
                if let lang = locale, !lang.isEmpty {
                    return lang.withCString { cLang in
                        applook_render_html_with_lang(cPath, cCss, cLang)
                    }
                }
                return applook_render_html_with_lang(cPath, cCss, nil)
            }

            if let css = customCSS, !css.isEmpty {
                return css.withCString { cCss in invokeWithLang(cCss) }
            }
            return invokeWithLang(nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 获取结构化 JSON 字符串（供宿主 App 调试与预览信息展示）
    static func inspectJSON(for fileURL: URL) -> String? {
        let ptr = fileURL.path.withCString { applook_inspect_json($0) }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 提取已归一化（含 iOS CgBI 还原）的标准 PNG 图标并转为 NSImage
    static func extractIconImage(for fileURL: URL, maxSize: UInt32 = 256) -> NSImage? {
        var len: Int = 0
        let ptr = fileURL.path.withCString { cPath in
            applook_extract_icon_png(cPath, maxSize, &len)
        }
        guard let ptr, len > 0 else { return nil }
        defer { applook_free_bytes(ptr, len) }
        let data = Data(bytes: ptr, count: len)
        return NSImage(data: data)
    }

    /// 读取用户可选的自定义样式表（位于扩展沙箱容器 Documents/custom.css）
    static func loadCustomCSS() -> String? {
        guard let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first else {
            return nil
        }
        let cssURL = docs.appendingPathComponent("custom.css")
        return try? String(contentsOf: cssURL, encoding: .utf8)
    }
}
