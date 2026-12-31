import AppKit
import AppLookCoreFFI
import Darwin
import Foundation

/// Swift 侧对 Rust 核心库 (libapplook_core.a) 的轻量安全封装
enum AppLookBridge {
    /// 批量预缓存 Switch 封面目录统计结果（与 Rust PrecacheReport 对齐）
    struct SwitchPrecacheReportDTO: Codable {
        var totalFiles: Int
        var matchedTitles: Int
        var cachedCount: Int
    }

    /// 跨平台统一缩略图角标样式（与 Rust BadgeStyleInfo 对齐）
    struct BadgeStyleDTO: Codable {
        var text: String
        var rgb: UInt32
    }

    /// Switch prod.keys 状态与校验结果（与 Rust ProdKeysStatus 对齐）
    struct ProdKeysStatusDTO: Codable {
        var found: Bool
        var path: String?
        var defaultPath: String?
        var headerKeyValid: Bool
        var appKeyCount: Int
        var titleKekCount: Int
        var error: String?
    }

    /// 跨平台更新检查结果（与 Rust UpdateCheckResult 对齐）
    struct UpdateAssetDTO: Codable {
        var name: String
        var downloadUrl: String
        var size: Int64
    }

    struct UpdateCheckDTO: Codable {
        var ok: Bool
        var hasUpdate: Bool
        var currentVersion: String
        var tag: String?
        var name: String?
        var body: String?
        var htmlUrl: String?
        var assets: [UpdateAssetDTO]
        var error: String?
    }

    struct Sha256VerifyDTO: Codable {
        var ok: Bool
        var sha256: String?
        var error: String?
    }

    /// 权威格式清单条目（与 Rust FormatDescriptorDTO 对齐）
    struct SupportedFormatDTO: Codable {
        var ext: String
        var groupId: String
        var group: String
        var title: String
        var mobileDefault: Bool
        var windowsAssociable: Bool
        var macosAssociable: Bool
        var thumbSupported: Bool
        var macosUtis: [String]
        var linuxMimes: [String]
    }

    /// 跨平台桌面壳层 14 语言公共词条（与 Rust ShellStrings 对齐）
    struct ShellStringsDTO: Codable {
        var htmlLang: String
        var btnPrev: String
        var btnNext: String
        var btnRename: String
        var btnUndo: String
        var btnIcon: String
        var btnUpdate: String
        var btnAbout: String
        var btnClose: String
        var aboutDesc: String
        var aboutOpenGithub: String
        var menuPrecacheSwitch: String
        var menuImportProdKeys: String
        var previewEntryUnavailable: String
        var statusUpToDate: String
        var statusUpdateAvailable: String
        var statusUpdateFailed: String
        var linkDownload: String
    }

    private final class PartialCallbackBox {
        let handler: (String) -> Void
        init(_ handler: @escaping (String) -> Void) {
            self.handler = handler
        }
    }

    private static let sharedHttpSession: URLSession = {
        let cfg = URLSessionConfiguration.ephemeral
        cfg.requestCachePolicy = .reloadIgnoringLocalCacheData
        let ver = (Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String) ?? "0.4"
        cfg.httpAdditionalHeaders = ["User-Agent": "AppLook/\(ver)"]
        return URLSession(configuration: cfg)
    }()

    /// 进程级一次性初始化：向 Rust 核心注入真实用户 Switch 共享缓存目录与 macOS 原生 URLSession 传输回调
    private static let runtimeConfigured: Void = {
        let cacheDir = sharedSwitchCacheDirectoryPath()
        cacheDir.withCString { applook_set_switch_cache_dir($0) }

        let getter: applook_http_get_fn = { urlPtr, timeoutMs, maxBytes, outLenPtr, outStatusPtr in
            outLenPtr?.pointee = 0
            outStatusPtr?.pointee = 0
            guard let urlPtr, maxBytes > 0 else { return nil }
            let urlStr = String(cString: urlPtr)
            guard let url = URL(string: urlStr) else { return nil }

            var req = URLRequest(url: url)
            req.httpMethod = "GET"
            let sec = max(0.5, Double(timeoutMs) / 1000.0)
            req.timeoutInterval = sec

            let sem = DispatchSemaphore(value: 0)
            var fetched: Data?
            var statusCode: Int32 = 0
            let task = AppLookBridge.sharedHttpSession.dataTask(with: req) { data, resp, err in
                defer { sem.signal() }
                if let http = resp as? HTTPURLResponse {
                    statusCode = Int32(http.statusCode)
                }
                guard err == nil,
                      (200..<300).contains(statusCode),
                      let data,
                      !data.isEmpty,
                      data.count <= maxBytes
                else { return }
                fetched = data
            }
            task.resume()
            if sem.wait(timeout: .now() + .milliseconds(Int(timeoutMs) + 600)) == .timedOut {
                task.cancel()
                return nil
            }
            outStatusPtr?.pointee = statusCode
            guard let payload = fetched, !payload.isEmpty else { return nil }
            let buf = UnsafeMutablePointer<UInt8>.allocate(capacity: payload.count)
            payload.copyBytes(to: buf, count: payload.count)
            outLenPtr?.pointee = payload.count
            return buf
        }

        let freer: applook_http_free_fn = { ptr, _ in
            ptr?.deallocate()
        }

        applook_register_http_getter(getter, freer)
    }()

    /// 确保 Rust 运行时已注册共享缓存路径与 macOS 原生 URLSession 传输器
    static func ensureRuntimeConfigured() {
        _ = runtimeConfigured
    }

    /// 计算非沙箱真实用户主目录（在 QLPreview / QLThumbnail 沙箱扩展下绕过容器重定向）
    static func realUserHomePath() -> String {
        if let pw = getpwuid(getuid()), let dir = pw.pointee.pw_dir {
            let path = String(cString: dir)
            if !path.isEmpty { return path }
        }
        let home = NSHomeDirectory()
        if let range = home.range(of: "/Library/Containers/") {
            return String(home[..<range.lowerBound])
        }
        return home
    }

    /// 跨宿主 App 与 Quick Look 扩展共享的 Switch 封面/图集磁盘缓存根目录
    static func sharedSwitchCacheDirectoryPath() -> String {
        "\(realUserHomePath())/Library/Caches/AppLook/switch"
    }

    /// 渲染应用包为完整本地化 HTML 字符串（默认自动透传 macOS 首选语言与可选自定义 CSS）
    static func renderHTML(
        for fileURL: URL,
        customCSS: String? = nil,
        locale: String? = L10n.preferredLocaleTag()
    ) -> String? {
        ensureRuntimeConfigured()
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
        ensureRuntimeConfigured()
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
        ensureRuntimeConfigured()
        var len: Int = 0
        let ptr = fileURL.path.withCString { cPath in
            applook_extract_icon_png(cPath, maxSize, &len)
        }
        guard let ptr, len > 0 else { return nil }
        defer { applook_free_bytes(ptr, len) }
        return Data(bytes: ptr, count: len)
    }

    /// 调用统一 Rust 缓存引擎拉取并落盘 Switch 官方封面/横幅/截图/元数据，返回前端可用 JSON
    static func fetchSwitchMetadataJSON(
        titleId: String,
        iconOnly: Bool = false,
        timeoutMs: UInt32 = 6500,
        onPartial: ((String) -> Void)? = nil
    ) -> String? {
        ensureRuntimeConfigured()
        let ptr: UnsafeMutablePointer<CChar>? = titleId.withCString { cTid in
            if let onPartial {
                let box = PartialCallbackBox(onPartial)
                let ud = Unmanaged.passUnretained(box).toOpaque()
                let cb: applook_switch_partial_cb = { jsonPtr, rawUd in
                    guard let jsonPtr, let rawUd else { return }
                    let holder = Unmanaged<PartialCallbackBox>.fromOpaque(rawUd).takeUnretainedValue()
                    holder.handler(String(cString: jsonPtr))
                }
                return applook_fetch_switch_meta_json(cTid, iconOnly ? 1 : 0, timeoutMs, cb, ud)
            }
            return applook_fetch_switch_meta_json(cTid, iconOnly ? 1 : 0, timeoutMs, nil, nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 针对单个 `.nsp` / `.xci` 按需补齐 Switch 本地磁盘缓存（供 Quick Look 预览与缩略图扩展调用）
    @discardableResult
    static func ensureSwitchCache(for fileURL: URL, iconOnly: Bool, timeoutMs: UInt32) -> Bool {
        ensureRuntimeConfigured()
        return fileURL.path.withCString { cPath in
            applook_ensure_switch_cache_for_path(cPath, iconOnly ? 1 : 0, timeoutMs) != 0
        }
    }

    /// 递归扫描目录并批量预缓存 Switch 官方封面与图集
    static func precacheSwitchDirectory(_ dirURL: URL) -> SwitchPrecacheReportDTO? {
        ensureRuntimeConfigured()
        let ptr = dirURL.path.withCString { applook_precache_switch_dir_json($0) }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        let json = String(cString: ptr)
        return try? JSONDecoder().decode(SwitchPrecacheReportDTO.self, from: Data(json.utf8))
    }

    /// 从 Rust 核心获取统一缩略图角标文案与 0xRRGGBB 品牌色（与 Windows / Linux 100% 同步）
    static func detectBadgeStyle(for fileURL: URL) -> BadgeStyleDTO? {
        let ptr = fileURL.path.withCString { applook_detect_badge_style_json($0) }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        let json = String(cString: ptr)
        return try? JSONDecoder().decode(BadgeStyleDTO.self, from: Data(json.utf8))
    }

    /// 提取游戏包单个原始条目字节（支持 PS4/PS5 PKG、Switch NSP/XCI 与解包目录）
    static func extractGameEntryData(for fileURL: URL, entryPath: String) -> Data? {
        var len: Int = 0
        let ptr = fileURL.path.withCString { cPath in
            entryPath.withCString { cEntry in
                applook_extract_game_entry(cPath, cEntry, &len)
            }
        }
        guard let ptr, len > 0 else { return nil }
        defer { applook_free_bytes(ptr, len) }
        return Data(bytes: ptr, count: len)
    }

    /// 获取格式化后的游戏包条目内联预览 JSON（直接喂给 `window.__applookShowEntryPreview`）
    static func previewGameEntryJSON(
        for fileURL: URL,
        entryPath: String,
        locale: String? = L10n.preferredLocaleTag()
    ) -> String? {
        let ptr: UnsafeMutablePointer<CChar>? = fileURL.path.withCString { cPath in
            entryPath.withCString { cEntry in
                if let lang = locale, !lang.isEmpty {
                    return lang.withCString { cLang in
                        applook_preview_game_entry_json(cPath, cEntry, cLang)
                    }
                }
                return applook_preview_game_entry_json(cPath, cEntry, nil)
            }
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return String(cString: ptr)
    }

    /// 批量导出游戏包全部媒体图集至目标目录，返回导出数量（失败返回 -1）
    static func exportGameImages(for fileURL: URL, to outDir: URL) -> Int {
        ensureRuntimeConfigured()
        return Int(fileURL.path.withCString { cPath in
            outDir.path.withCString { cOut in
                applook_export_game_images(cPath, cOut)
            }
        })
    }

    /// 批量导出 PS4/PS5 PKG 内置高清奖杯图标至目标目录，返回导出数量（失败返回 -1）
    static func exportTrophyIcons(for fileURL: URL, to outDir: URL) -> Int {
        Int(fileURL.path.withCString { cPath in
            outDir.path.withCString { cOut in
                applook_export_trophy_icons(cPath, cOut)
            }
        })
    }

    /// 探测本机 Switch prod.keys 状态
    static func prodKeysStatus() -> ProdKeysStatusDTO? {
        ensureRuntimeConfigured()
        guard let ptr = applook_prod_keys_status_json() else { return nil }
        defer { applook_free_string(ptr) }
        return try? JSONDecoder().decode(ProdKeysStatusDTO.self, from: Data(String(cString: ptr).utf8))
    }

    /// 校验并原子导入用户选择的 Switch prod.keys
    static func importProdKeys(from srcURL: URL) -> ProdKeysStatusDTO? {
        ensureRuntimeConfigured()
        let ptr = srcURL.path.withCString { applook_import_prod_keys_json($0) }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return try? JSONDecoder().decode(ProdKeysStatusDTO.self, from: Data(String(cString: ptr).utf8))
    }

    /// 通过跨平台 Rust 更新引擎检查 GitHub Releases 最新版本（复用 macOS 原生 URLSession）
    static func checkUpdate(currentVersion: String, repo: String? = nil) -> UpdateCheckDTO? {
        ensureRuntimeConfigured()
        let ptr: UnsafeMutablePointer<CChar>? = currentVersion.withCString { cVer in
            if let repo, !repo.isEmpty {
                return repo.withCString { cRepo in applook_check_update_json(cVer, cRepo) }
            }
            return applook_check_update_json(cVer, nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return try? JSONDecoder().decode(UpdateCheckDTO.self, from: Data(String(cString: ptr).utf8))
    }

    /// 通过 Rust 统一流式 SHA-256 引擎校验下载文件是否匹配 SHA256SUMS.txt
    static func verifyFileSha256Sums(fileURL: URL, assetName: String, sumsText: String) -> Sha256VerifyDTO? {
        let ptr = fileURL.path.withCString { cFile in
            assetName.withCString { cAsset in
                sumsText.withCString { cSums in
                    applook_verify_file_sha256_sums(cFile, cAsset, cSums)
                }
            }
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return try? JSONDecoder().decode(Sha256VerifyDTO.self, from: Data(String(cString: ptr).utf8))
    }

    /// 读取权威跨平台支持格式注册表
    static func supportedFormats(locale: String? = L10n.preferredLocaleTag()) -> [SupportedFormatDTO] {
        let ptr: UnsafeMutablePointer<CChar>?
        if let lang = locale, !lang.isEmpty {
            ptr = lang.withCString { applook_supported_formats_json($0) }
        } else {
            ptr = applook_supported_formats_json(nil)
        }
        guard let ptr else { return [] }
        defer { applook_free_string(ptr) }
        return (try? JSONDecoder().decode([SupportedFormatDTO].self, from: Data(String(cString: ptr).utf8))) ?? []
    }

    /// 读取跨平台桌面壳层 14 国语言公共词条
    static func shellStrings(locale: String? = L10n.preferredLocaleTag()) -> ShellStringsDTO? {
        let ptr: UnsafeMutablePointer<CChar>?
        if let lang = locale, !lang.isEmpty {
            ptr = lang.withCString { applook_shell_strings_json($0) }
        } else {
            ptr = applook_shell_strings_json(nil)
        }
        guard let ptr else { return nil }
        defer { applook_free_string(ptr) }
        return try? JSONDecoder().decode(ShellStringsDTO.self, from: Data(String(cString: ptr).utf8))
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
