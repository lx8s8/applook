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

    /// 获取结构化 JSON 字符串（供宿主 App 调试与导出报告）
    static func inspectJSON(for fileURL: URL) -> String? {
        let ptr = fileURL.path.withCString { applook_inspect_json($0) }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 导出结构化 Markdown 审计报告
    static func renderMarkdown(
        for fileURL: URL,
        locale: String? = L10n.preferredLocaleTag()
    ) -> String? {
        let ptr: UnsafeMutablePointer<CChar>? = fileURL.path.withCString { cPath in
            if let lang = locale, !lang.isEmpty {
                return lang.withCString { applook_render_markdown_with_lang(cPath, $0) }
            }
            return applook_render_markdown_with_lang(cPath, nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 对比两个应用包并渲染为本地化 HTML 视图
    static func diffHTML(
        oldURL: URL,
        newURL: URL,
        customCSS: String? = nil,
        locale: String? = L10n.preferredLocaleTag()
    ) -> String? {
        let ptr: UnsafeMutablePointer<CChar>? = oldURL.path.withCString { cOld in
            newURL.path.withCString { cNew in
                let invoke: (UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>? = { cCss in
                    if let lang = locale, !lang.isEmpty {
                        return lang.withCString { applook_diff_html_with_lang(cOld, cNew, cCss, $0) }
                    }
                    return applook_diff_html_with_lang(cOld, cNew, cCss, nil)
                }
                if let css = customCSS, !css.isEmpty {
                    return css.withCString { invoke($0) }
                }
                return invoke(nil)
            }
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 提取已归一化（含 iOS CgBI 还原）的标准 PNG 图标原始字节
    static func extractIconPNGData(for fileURL: URL, maxSize: UInt32 = 512) -> Data? {
        var len: Int = 0
        let ptr = fileURL.path.withCString { cPath in
            applook_extract_icon_png(cPath, maxSize, &len)
        }
        guard let ptr, len > 0 else { return nil }
        defer { applook_free_bytes(ptr, len) }
        return Data(bytes: ptr, count: len)
    }

    /// 提取已归一化（含 iOS CgBI 还原）的标准 PNG 图标并转为 NSImage
    static func extractIconImage(for fileURL: URL, maxSize: UInt32 = 256) -> NSImage? {
        guard let data = extractIconPNGData(for: fileURL, maxSize: maxSize) else { return nil }
        return NSImage(data: data)
    }

    /// 结合文件头魔数精确识别包徽章（区分 macOS PKG 与 PS5 / PS4 / PS3 游戏包）
    static func detectBadge(for fileURL: URL) -> String? {
        let ptr = fileURL.path.withCString { applook_detect_badge($0) }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 按元数据模板生成建议规范文件名（支持移动应用包与主机游戏包）
    static func suggestFilename(for fileURL: URL, pattern: String? = nil) -> String? {
        let ptr: UnsafeMutablePointer<CChar>? = fileURL.path.withCString { cPath in
            if let pat = pattern, !pat.isEmpty {
                return pat.withCString { cPat in applook_suggest_filename(cPath, cPat) }
            }
            return applook_suggest_filename(cPath, nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 批量重命名计划条目（与 Rust RenamePlanItem 对齐）
    struct RenamePlanItemDTO: Codable {
        var old_path: String
        var new_path: String
        var changed: Bool
        var note: String?
    }

    struct BatchRenamePlanResponse: Codable {
        var items: [RenamePlanItemDTO]
        var error: String?
    }

    struct BatchRenameApplyResponse: Codable {
        var applied: Int
        var log_path: String?
        var error: String?
    }

    /// 扫描目录并生成批量重命名计划
    static func planBatchRename(
        dirURL: URL,
        recursive: Bool,
        pattern: String?
    ) -> BatchRenamePlanResponse? {
        let ptr: UnsafeMutablePointer<CChar>? = dirURL.path.withCString { cDir in
            let rec: Int32 = recursive ? 1 : 0
            if let pat = pattern, !pat.isEmpty {
                return pat.withCString { cPat in applook_plan_batch_rename_json(cDir, rec, cPat) }
            }
            return applook_plan_batch_rename_json(cDir, rec, nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        let json = String(cString: ptr)
        return try? JSONDecoder().decode(BatchRenamePlanResponse.self, from: Data(json.utf8))
    }

    /// 执行批量重命名计划并写入标准 JSON 撤销记录
    static func applyBatchRename(
        items: [RenamePlanItemDTO],
        logDirURL: URL?
    ) -> BatchRenameApplyResponse? {
        guard let data = try? JSONEncoder().encode(items),
              let planJson = String(data: data, encoding: .utf8)
        else { return nil }
        let ptr: UnsafeMutablePointer<CChar>? = planJson.withCString { cPlan in
            if let logPath = logDirURL?.path, !logPath.isEmpty {
                return logPath.withCString { cLog in applook_apply_batch_rename_json(cPlan, cLog) }
            }
            return applook_apply_batch_rename_json(cPlan, nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        let json = String(cString: ptr)
        return try? JSONDecoder().decode(BatchRenameApplyResponse.self, from: Data(json.utf8))
    }

    /// 按回滚日志还原批量重命名结果
    static func revertRenameLog(logURL: URL, dryRun: Bool = false) -> BatchRenamePlanResponse? {
        let ptr: UnsafeMutablePointer<CChar>? = logURL.path.withCString { cLog in
            applook_revert_rename_log_json(cLog, dryRun ? 1 : 0)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        let json = String(cString: ptr)
        return try? JSONDecoder().decode(BatchRenamePlanResponse.self, from: Data(json.utf8))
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
