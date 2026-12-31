import AppKit
import UniformTypeIdentifiers
import WebKit

/// 宿主应用入口：支持单包预览、双包 Diff 对比、导出 PNG/Markdown/JSON、一键 ADB 安装与系统文件关联管理
@main
final class AppDelegate: NSObject, NSApplicationDelegate, WKNavigationDelegate, WKScriptMessageHandler {
    private var window: NSWindow!
    /// 双 WKWebView 零闪烁缓冲：后台离屏加载新 HTML，首帧就绪后再无缝切换，杜绝深/浅色切包闪白
    private var webView: WKWebView!
    private var standbyWebView: WKWebView!
    private var loadGeneration: Int = 0
    private var pendingSwapGeneration: Int = 0
    private var statusLabel: NSTextField!
    private var exportBtn: NSButton!
    private var renameBtn: NSButton!
    private var undoRenameBtn: NSButton!
    private var updateBtn: NSButton!
    private var adbBtn: NSButton!
    private var associationWC: FileAssociationWindowController?
    private var batchRenameWC: BatchRenameWindowController?
    private var updateWC: UpdateWindowController?
    private var aboutWC: AboutWindowController?
    private var latestRelease: ReleaseInfo?
    private var lastRenamePair: (from: URL, to: URL)?
    private var pendingOpenURLs: [URL] = []
    private var currentFileURL: URL?
    private var detectedAdbPath: String?

    private var isZh: Bool {
        L10n.current == .zhHans || L10n.current == .zhHant
    }

    static func main() {
        let app = NSApplication.shared
        let delegate = AppDelegate()
        app.delegate = delegate
        app.setActivationPolicy(.regular)
        app.run()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        detectedAdbPath = findAdbExecutable()
        buildMainMenu()
        buildWindow()
        if pendingOpenURLs.count >= 2 {
            let pair = Array(pendingOpenURLs.prefix(2))
            pendingOpenURLs.removeAll()
            compareFiles(oldURL: pair[0], newURL: pair[1])
        } else if let url = pendingOpenURLs.first {
            pendingOpenURLs.removeAll()
            previewFile(url)
        } else {
            showWelcomePage()
        }

        // 启动后延迟 2 秒后台静默检测 GitHub Releases 新版
        DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) { [weak self] in
            self?.checkUpdatesSilently()
        }
    }

    /// 接收通过系统双击、Finder/RustyFiles「打开方式 -> AppLook」传入的文件（传入 2 个文件时自动进入对比模式）
    func application(_ application: NSApplication, open urls: [URL]) {
        guard !urls.isEmpty else { return }
        if window == nil || webView == nil {
            pendingOpenURLs = urls
            return
        }
        if urls.count >= 2 {
            compareFiles(oldURL: urls[0], newURL: urls[1])
        } else {
            previewFile(urls[0])
        }
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    /// 兼容传统单文件打开回调
    func application(_ sender: NSApplication, openFile filename: String) -> Bool {
        application(NSApp, open: [URL(fileURLWithPath: filename)])
        return true
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        webView.reload()
    }

    /// 离屏备用 WebView 渲染完毕后瞬间切换显示，实现 0 帧白屏闪烁的无缝切换
    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        guard webView === standbyWebView, pendingSwapGeneration == loadGeneration else { return }
        standbyWebView.isHidden = false
        self.webView.isHidden = true
        swap(&self.webView, &self.standbyWebView)
    }

    /// 接收预览页 JS 统一宿主消息（applookHost）与兼容消息，分发全套桌面端高级能力
    func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
        if message.name == "applookHost", let body = message.body as? [String: Any], let type = body["type"] as? String {
            switch type {
            case "applook:card":
                handleCardExportMessage(body)
            case "applook:fetch_switch_meta":
                if let tid = body["titleId"] as? String, !tid.isEmpty {
                    handleSwitchMetadataRequest(titleId: tid, from: message.webView)
                }
            case "applook:preview_entry":
                if let entryPath = body["entryPath"] as? String, !entryPath.isEmpty {
                    handlePreviewGameEntry(entryPath: entryPath, from: message.webView)
                }
            case "applook:extract_entry":
                if let entryPath = body["entryPath"] as? String, !entryPath.isEmpty {
                    handleExtractGameEntry(entryPath: entryPath)
                }
            case "applook:export_images":
                handleBatchExportGameImages()
            case "applook:export_trophy_icons":
                handleBatchExportTrophyIcons()
            default:
                break
            }
            return
        }

        if message.name == "applookSwitch",
           let body = message.body as? [String: Any],
           let tid = body["titleId"] as? String,
           !tid.isEmpty
        {
            handleSwitchMetadataRequest(titleId: tid, from: message.webView)
            return
        }

        if message.name == "applookCard", let body = message.body as? [String: Any] {
            handleCardExportMessage(body)
        }
    }

    private func handleCardExportMessage(_ body: [String: Any]) {
        guard let action = body["action"] as? String,
              let b64 = body["base64"] as? String,
              let data = Data(base64Encoded: b64)
        else { return }

        let filename = (body["filename"] as? String).flatMap { $0.isEmpty ? nil : $0 } ?? "applook-card.png"
        if action == "save" {
            saveData(data, suggestedName: filename, contentType: .png)
        } else if action == "copy", let img = NSImage(data: data) {
            let pb = NSPasteboard.general
            pb.clearContents()
            pb.writeObjects([img])
            statusLabel.stringValue = isZh ? "✓ 已复制分享卡片图片到剪贴板" : "✓ Card image copied to clipboard"
        }
    }

    /// 后台调用统一 Rust 引擎提取并格式化游戏包单个条目，推送至预览抽屉
    private func handlePreviewGameEntry(entryPath: String, from targetWebView: WKWebView?) {
        guard let fileURL = currentFileURL else { return }
        let gen = loadGeneration
        weak var wv = targetWebView ?? webView
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            guard let json = AppLookBridge.previewGameEntryJSON(for: fileURL, entryPath: entryPath) else { return }
            DispatchQueue.main.async {
                guard let self, self.loadGeneration == gen, let view = wv else { return }
                let script = "if (window.__applookShowEntryPreview) window.__applookShowEntryPreview(\(json));"
                view.evaluateJavaScript(script, completionHandler: nil)
            }
        }
    }

    /// 弹出保存面板并提取游戏包内单个原始条目至磁盘
    private func handleExtractGameEntry(entryPath: String) {
        guard let fileURL = currentFileURL else { return }
        let suggestedName = URL(fileURLWithPath: entryPath).lastPathComponent
        let panel = NSSavePanel()
        panel.nameFieldStringValue = suggestedName.isEmpty ? "entry.bin" : suggestedName
        guard panel.runModal() == .OK, let dest = panel.url else { return }

        statusLabel.stringValue = isZh ? "正在提取 \(suggestedName)…" : "Extracting \(suggestedName)…"
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let data = AppLookBridge.extractGameEntryData(for: fileURL, entryPath: entryPath)
            DispatchQueue.main.async {
                guard let self else { return }
                guard let data else {
                    self.showAlert(
                        title: self.isZh ? "提取失败" : "Extract Failed",
                        message: self.isZh ? "该条目暂不支持直接提取（可能已加密或超限）。" : "Unable to extract this entry."
                    )
                    return
                }
                do {
                    try data.write(to: dest)
                    self.statusLabel.stringValue = (self.isZh ? "✓ 已提取至：" : "✓ Extracted: ") + dest.lastPathComponent
                } catch {
                    self.showAlert(title: self.isZh ? "保存失败" : "Save Failed", message: error.localizedDescription)
                }
            }
        }
    }

    /// 选择目录并批量导出当前游戏包的全部媒体图集
    private func handleBatchExportGameImages() {
        guard let fileURL = currentFileURL else { return }
        let panel = NSOpenPanel()
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.canCreateDirectories = true
        panel.allowsMultipleSelection = false
        panel.message = isZh ? "选择保存全部游戏图集的文件夹" : "Choose folder to export all images"
        guard panel.runModal() == .OK, let outDir = panel.url else { return }

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let cnt = AppLookBridge.exportGameImages(for: fileURL, to: outDir)
            DispatchQueue.main.async {
                guard let self else { return }
                if cnt > 0 {
                    self.statusLabel.stringValue = self.isZh
                        ? "✓ 已导出 \(cnt) 张图片至 \(outDir.lastPathComponent)"
                        : "✓ Exported \(cnt) images → \(outDir.lastPathComponent)"
                } else {
                    self.statusLabel.stringValue = self.isZh ? "无可导出图片" : "No images exported"
                }
            }
        }
    }

    /// 选择目录并批量导出当前 PS4/PS5 PKG 的全部高清奖杯图标
    private func handleBatchExportTrophyIcons() {
        guard let fileURL = currentFileURL else { return }
        let panel = NSOpenPanel()
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.canCreateDirectories = true
        panel.allowsMultipleSelection = false
        panel.message = isZh ? "选择保存全部奖杯图标的文件夹" : "Choose folder to export trophy icons"
        guard panel.runModal() == .OK, let outDir = panel.url else { return }

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let cnt = AppLookBridge.exportTrophyIcons(for: fileURL, to: outDir)
            DispatchQueue.main.async {
                guard let self else { return }
                if cnt > 0 {
                    self.statusLabel.stringValue = self.isZh
                        ? "✓ 已导出 \(cnt) 个奖杯图标至 \(outDir.lastPathComponent)"
                        : "✓ Exported \(cnt) trophy icons → \(outDir.lastPathComponent)"
                } else {
                    self.statusLabel.stringValue = self.isZh ? "未找到可导出奖杯图标" : "No trophy icons exported"
                }
            }
        }
    }

    /// 后台调用统一 Rust 缓存引擎拉取并落盘 Switch 官方封面/图集/元数据，分段渐进回推至预览页面
    private func handleSwitchMetadataRequest(titleId: String, from targetWebView: WKWebView?) {
        let gen = loadGeneration
        let targetPath = currentFileURL?.path
        weak var wv = targetWebView ?? webView

        DispatchQueue.global(qos: .utility).async { [weak self] in
            var notifiedFinder = false
            let pushJson: (String, Bool) -> Void = { json, isFinal in
                let isFreshDownload = json.contains("\"fromCache\":false")
                if !notifiedFinder && isFreshDownload {
                    notifiedFinder = true
                    let proc = Process()
                    proc.executableURL = URL(fileURLWithPath: "/usr/bin/qlmanage")
                    proc.arguments = ["-r", "cache"]
                    proc.standardOutput = Pipe()
                    proc.standardError = Pipe()
                    try? proc.run()
                }
                DispatchQueue.main.async {
                    guard let self, self.loadGeneration == gen, let view = wv else { return }
                    let script = "if (window.__applookApplySwitchMeta) window.__applookApplySwitchMeta(\(json));"
                    view.evaluateJavaScript(script, completionHandler: nil)
                    if let p = targetPath {
                        NSWorkspace.shared.noteFileSystemChanged(p)
                    }
                    if isFinal {
                        self.statusLabel.stringValue = self.isZh
                            ? "✓ Switch 官方封面与图集已缓存 (\(titleId))"
                            : "✓ Switch cover & artwork cached (\(titleId))"
                    }
                }
            }

            if let fullJson = AppLookBridge.fetchSwitchMetadataJSON(
                titleId: titleId,
                iconOnly: false,
                timeoutMs: 6500,
                onPartial: { partialJson in
                    pushJson(partialJson, false)
                }
            ) {
                pushJson(fullJson, true)
            }
        }
    }

    /// 拦截预览页内点击外部官网链接，改用系统默认浏览器打开（防止覆盖当前应用包预览）
    func webView(
        _ webView: WKWebView,
        decidePolicyFor navigationAction: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        if navigationAction.navigationType == .linkActivated,
           let url = navigationAction.request.url,
           let scheme = url.scheme?.lowercased(),
           scheme == "http" || scheme == "https"
        {
            NSWorkspace.shared.open(url)
            decisionHandler(.cancel)
            return
        }
        decisionHandler(.allow)
    }

    private func buildMainMenu() {
        let s = L10n.s
        let mainMenu = NSMenu()
        let appMenuItem = NSMenuItem()
        mainMenu.addItem(appMenuItem)
        let appMenu = NSMenu()
        appMenu.addItem(
            withTitle: s.menuAbout,
            action: #selector(openAboutWindow),
            keyEquivalent: ""
        )
        appMenu.addItem(
            withTitle: s.menuGitHub,
            action: #selector(openGitHubRepo),
            keyEquivalent: ""
        )
        appMenu.addItem(.separator())
        appMenu.addItem(
            withTitle: s.menuFileAssoc,
            action: #selector(openFileAssociations),
            keyEquivalent: ","
        )
        appMenu.addItem(
            withTitle: s.menuImportProdKeys,
            action: #selector(importSwitchProdKeys),
            keyEquivalent: ""
        )
        let precacheTitle = AppLookBridge.shellStrings()?.menuPrecacheSwitch
            ?? (isZh ? "批量预缓存 Switch 封面目录…" : "Pre-cache Switch Covers Folder…")
        appMenu.addItem(
            withTitle: precacheTitle,
            action: #selector(precacheSwitchCoversDirectory),
            keyEquivalent: ""
        )
        appMenu.addItem(
            withTitle: s.menuCheckUpdates,
            action: #selector(checkUpdatesManually),
            keyEquivalent: "u"
        )
        appMenu.addItem(.separator())
        appMenu.addItem(
            withTitle: s.menuQuit,
            action: #selector(NSApplication.terminate(_:)),
            keyEquivalent: "q"
        )
        appMenuItem.submenu = appMenu

        let fileMenuItem = NSMenuItem()
        mainMenu.addItem(fileMenuItem)
        let fileMenu = NSMenu(title: s.menuFile)
        fileMenu.addItem(withTitle: s.menuOpen, action: #selector(chooseFile), keyEquivalent: "o")
        fileMenu.addItem(
            withTitle: s.menuCompare,
            action: #selector(chooseDiffFile),
            keyEquivalent: "d"
        )
        fileMenu.addItem(
            withTitle: s.menuBatchRename,
            action: #selector(openBatchRenameWindow),
            keyEquivalent: "r"
        )
        fileMenu.addItem(.separator())
        fileMenu.addItem(
            withTitle: s.menuExportIcon,
            action: #selector(exportIconPNG),
            keyEquivalent: "i"
        )
        fileMenu.addItem(
            withTitle: s.menuExportMd,
            action: #selector(exportMarkdownReport),
            keyEquivalent: "e"
        )
        fileMenu.addItem(
            withTitle: s.menuExportJson,
            action: #selector(exportJSONReport),
            keyEquivalent: "j"
        )
        fileMenuItem.submenu = fileMenu

        NSApp.mainMenu = mainMenu
    }

    private func buildWindow() {
        let s = L10n.s
        let contentRect = NSRect(x: 0, y: 0, width: 920, height: 600)
        window = NSWindow(
            contentRect: contentRect,
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = s.windowTitle
        window.minSize = NSSize(width: 700, height: 480)
        window.backgroundColor = .windowBackgroundColor
        window.center()

        let root = DropContainerView(frame: contentRect) { [weak self] urls in
            guard let self else { return }
            if urls.count >= 2 {
                self.compareFiles(oldURL: urls[0], newURL: urls[1])
            } else if let first = urls.first {
                self.previewFile(first)
            }
        }
        root.autoresizingMask = [.width, .height]

        // 顶部操作栏
        let toolbar = NSStackView()
        toolbar.orientation = .horizontal
        toolbar.spacing = 7
        toolbar.alignment = .centerY
        toolbar.translatesAutoresizingMaskIntoConstraints = false

        let openFileBtn = NSButton(title: s.btnOpen, target: self, action: #selector(chooseFile))
        openFileBtn.bezelStyle = .rounded

        let diffBtn = NSButton(
            title: s.btnDiff,
            target: self,
            action: #selector(chooseDiffFile)
        )
        diffBtn.bezelStyle = .rounded

        exportBtn = NSButton(
            title: s.btnExport,
            target: self,
            action: #selector(showExportMenu(_:))
        )
        exportBtn.bezelStyle = .rounded
        exportBtn.isEnabled = false

        renameBtn = NSButton(
            title: s.btnRename,
            target: self,
            action: #selector(showRenameMenu(_:))
        )
        renameBtn.bezelStyle = .rounded
        renameBtn.isEnabled = true

        undoRenameBtn = NSButton(
            title: s.btnUndo,
            target: self,
            action: #selector(undoLastRename)
        )
        undoRenameBtn.bezelStyle = .rounded
        undoRenameBtn.isHidden = true

        adbBtn = NSButton(
            title: s.btnAdbInstall,
            target: self,
            action: #selector(installViaAdb)
        )
        adbBtn.bezelStyle = .rounded
        adbBtn.isHidden = true

        let assocBtn = NSButton(title: s.btnFileAssoc, target: self, action: #selector(openFileAssociations))
        assocBtn.bezelStyle = .rounded

        let openExtBtn = NSButton(
            title: s.btnQLExt,
            target: self,
            action: #selector(openExtensionSettings)
        )
        openExtBtn.bezelStyle = .rounded

        updateBtn = NSButton(
            title: s.btnUpdates,
            target: self,
            action: #selector(onUpdateButtonClicked)
        )
        updateBtn.bezelStyle = .rounded

        let aboutBtn = NSButton(
            title: s.btnAbout,
            target: self,
            action: #selector(openAboutWindow)
        )
        aboutBtn.bezelStyle = .rounded

        statusLabel = NSTextField(labelWithString: s.statusIdle)
        statusLabel.textColor = .secondaryLabelColor
        statusLabel.lineBreakMode = .byTruncatingMiddle
        statusLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)

        toolbar.addArrangedSubview(openFileBtn)
        toolbar.addArrangedSubview(diffBtn)
        toolbar.addArrangedSubview(exportBtn)
        toolbar.addArrangedSubview(renameBtn)
        toolbar.addArrangedSubview(undoRenameBtn)
        toolbar.addArrangedSubview(adbBtn)
        toolbar.addArrangedSubview(assocBtn)
        toolbar.addArrangedSubview(openExtBtn)
        toolbar.addArrangedSubview(updateBtn)
        toolbar.addArrangedSubview(aboutBtn)
        toolbar.addArrangedSubview(statusLabel)

        webView = makeWebView()
        standbyWebView = makeWebView()
        standbyWebView.isHidden = true

        root.addSubview(toolbar)
        root.addSubview(webView)
        root.addSubview(standbyWebView)

        NSLayoutConstraint.activate([
            toolbar.topAnchor.constraint(equalTo: root.topAnchor, constant: 10),
            toolbar.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 14),
            toolbar.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -14),

            webView.topAnchor.constraint(equalTo: toolbar.bottomAnchor, constant: 8),
            webView.leadingAnchor.constraint(equalTo: root.leadingAnchor),
            webView.trailingAnchor.constraint(equalTo: root.trailingAnchor),
            webView.bottomAnchor.constraint(equalTo: root.bottomAnchor),

            standbyWebView.topAnchor.constraint(equalTo: webView.topAnchor),
            standbyWebView.leadingAnchor.constraint(equalTo: webView.leadingAnchor),
            standbyWebView.trailingAnchor.constraint(equalTo: webView.trailingAnchor),
            standbyWebView.bottomAnchor.constraint(equalTo: webView.bottomAnchor),
        ])

        window.contentView = root
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    private func makeWebView() -> WKWebView {
        let config = WKWebViewConfiguration()
        config.userContentController.add(self, name: "applookHost")
        config.userContentController.add(self, name: "applookCard")
        config.userContentController.add(self, name: "applookSwitch")
        let wv = WKWebView(frame: .zero, configuration: config)
        // 关闭 WebKit 默认纯白背景绘制，避免深色模式或切页瞬间闪白帧
        wv.setValue(false, forKey: "drawsBackground")
        wv.navigationDelegate = self
        wv.translatesAutoresizingMaskIntoConstraints = false
        return wv
    }

    /// 无闪烁加载 HTML：首次直接加载，后续切换均在离屏备用 WebView 就绪后原子交换显示
    private func loadHTMLSmoothly(_ html: String) {
        if webView.url == nil && webView.isHidden == false && loadGeneration <= 1 {
            webView.loadHTMLString(html, baseURL: nil)
            return
        }
        pendingSwapGeneration = loadGeneration
        standbyWebView.loadHTMLString(html, baseURL: nil)
    }

    @objc private func chooseFile() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        // 允许直接选择 PS5 App / PS3 / Wii U NUS / Xbox 360 GOD 解包游戏目录与 .xcarchive
        panel.canChooseDirectories = true
        panel.allowsMultipleSelection = true
        panel.message = L10n.s.openPanelMessage
        if panel.runModal() == .OK {
            if panel.urls.count >= 2 {
                compareFiles(oldURL: panel.urls[0], newURL: panel.urls[1])
            } else if let url = panel.url {
                previewFile(url)
            }
        }
    }

    /// 触发双包对比：若已打开一个包则选择新包与之对比；否则一次选择两个包
    @objc private func chooseDiffFile() {
        if let base = currentFileURL {
            let panel = NSOpenPanel()
            panel.canChooseFiles = true
            panel.canChooseDirectories = false
            panel.allowsMultipleSelection = false
            panel.message = isZh
                ? "选择要与「\(base.lastPathComponent)」对比的文件"
                : "Select a second package to compare against \(base.lastPathComponent)"
            if panel.runModal() == .OK, let target = panel.url {
                compareFiles(oldURL: base, newURL: target)
            }
        } else {
            let panel = NSOpenPanel()
            panel.canChooseFiles = true
            panel.canChooseDirectories = false
            panel.allowsMultipleSelection = true
            panel.message = isZh
                ? "按住 ⌘ 选择两个文件进行对比"
                : "Hold ⌘ and select two packages (Old vs New) to compare"
            if panel.runModal() == .OK, panel.urls.count >= 2 {
                compareFiles(oldURL: panel.urls[0], newURL: panel.urls[1])
            }
        }
    }

    @objc private func showExportMenu(_ sender: NSButton) {
        let menu = NSMenu()
        menu.addItem(
            withTitle: isZh ? "导出图标 (.png)" : "Export Icon (.png)",
            action: #selector(exportIconPNG),
            keyEquivalent: ""
        )
        menu.addItem(
            withTitle: isZh ? "导出报告 (.md)" : "Export Report (.md)",
            action: #selector(exportMarkdownReport),
            keyEquivalent: ""
        )
        menu.addItem(
            withTitle: isZh ? "导出数据 (.json)" : "Export Data (.json)",
            action: #selector(exportJSONReport),
            keyEquivalent: ""
        )
        menu.popUp(positioning: nil, at: NSPoint(x: 0, y: sender.bounds.height + 4), in: sender)
    }

    @objc private func exportIconPNG() {
        guard let url = currentFileURL else { return }
        guard let data = AppLookBridge.extractIconPNGData(for: url, maxSize: 512) else {
            showAlert(
                title: isZh ? "未找到可导出图标" : "No Icon Available",
                message: isZh ? "该应用包未包含可提取的应用图标。" : "This package does not contain an extractable icon."
            )
            return
        }
        let stem = url.deletingPathExtension().lastPathComponent
        saveData(data, suggestedName: "\(stem)-icon.png", contentType: .png)
    }

    @objc private func exportMarkdownReport() {
        guard let url = currentFileURL, let md = AppLookBridge.renderMarkdown(for: url),
              let data = md.data(using: .utf8)
        else { return }
        let stem = url.deletingPathExtension().lastPathComponent
        saveData(data, suggestedName: "\(stem)-report.md", contentType: .plainText)
    }

    @objc private func exportJSONReport() {
        guard let url = currentFileURL, let json = AppLookBridge.inspectJSON(for: url),
              let data = json.data(using: .utf8)
        else { return }
        let stem = url.deletingPathExtension().lastPathComponent
        saveData(data, suggestedName: "\(stem)-inspect.json", contentType: .json)
    }

    private func saveData(_ data: Data, suggestedName: String, contentType: UTType) {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = suggestedName
        panel.allowedContentTypes = [contentType]
        if panel.runModal() == .OK, let dest = panel.url {
            do {
                try data.write(to: dest)
                statusLabel.stringValue = (isZh ? "✓ 已导出至：" : "✓ Exported: ") + dest.lastPathComponent
            } catch {
                showAlert(title: isZh ? "导出失败" : "Export Failed", message: error.localizedDescription)
            }
        }
    }

    /// 自动探测本机 adb 路径并一键安装当前预览的 APK
    @objc private func installViaAdb() {
        guard let url = currentFileURL, let adb = detectedAdbPath ?? findAdbExecutable() else { return }
        adbBtn.isEnabled = false
        statusLabel.stringValue = isZh ? "正在通过 ADB 安装 \(url.lastPathComponent)…" : "Installing via adb…"

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let proc = Process()
            proc.executableURL = URL(fileURLWithPath: adb)
            proc.arguments = ["install", "-r", url.path]
            let pipe = Pipe()
            proc.standardOutput = pipe
            proc.standardError = pipe
            do {
                try proc.run()
                proc.waitUntilExit()
                let outData = pipe.fileHandleForReading.readDataToEndOfFile()
                let output = String(data: outData, encoding: .utf8)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
                let ok = proc.terminationStatus == 0
                DispatchQueue.main.async {
                    guard let self else { return }
                    self.adbBtn.isEnabled = true
                    self.statusLabel.stringValue = ok
                        ? (self.isZh ? "✓ ADB 安装成功" : "✓ ADB Install Succeeded")
                        : (self.isZh ? "ADB 安装失败" : "ADB Install Failed")
                    self.showAlert(
                        title: ok
                            ? (self.isZh ? "ADB 安装成功" : "ADB Install Succeeded")
                            : (self.isZh ? "ADB 安装失败" : "ADB Install Failed"),
                        message: output.isEmpty ? (ok ? "Success" : "Exit code \(proc.terminationStatus)") : output
                    )
                }
            } catch {
                DispatchQueue.main.async {
                    guard let self else { return }
                    self.adbBtn.isEnabled = true
                    self.showAlert(title: "ADB Error", message: error.localizedDescription)
                }
            }
        }
    }

    private func findAdbExecutable() -> String? {
        let home = FileManager.default.homeDirectoryForCurrentUser.path
        let candidates = [
            "\(home)/Library/Android/sdk/platform-tools/adb",
            "/opt/homebrew/bin/adb",
            "/usr/local/bin/adb",
        ]
        for p in candidates where FileManager.default.isExecutableFile(atPath: p) {
            return p
        }
        return nil
    }

    private func showAlert(title: String, message: String) {
        let alert = NSAlert()
        alert.messageText = title
        alert.informativeText = message
        alert.runModal()
    }

    @objc private func openFileAssociations() {
        if associationWC == nil {
            associationWC = FileAssociationWindowController()
        }
        associationWC?.refreshStates()
        associationWC?.showWindow(nil)
        associationWC?.window?.center()
    }

    /// 引导用户选择自备 Switch prod.keys 并经 Rust 核心校验合法性后原子写入标准配置目录（绝不内置任何密钥）
    @objc private func importSwitchProdKeys() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        panel.message = isZh
            ? "选择 Switch prod.keys 文件（用于解析 .nsp / .xci 封面与标题）"
            : "Select your Switch prod.keys file (for offline .nsp / .xci title & icon parsing)"
        guard panel.runModal() == .OK, let src = panel.url else { return }

        guard let status = AppLookBridge.importProdKeys(from: src) else {
            showAlert(
                title: isZh ? "导入 prod.keys 失败" : "Import Failed",
                message: isZh ? "无法调用核心校验模块。" : "Core validation unavailable."
            )
            return
        }
        if let err = status.error, !err.isEmpty {
            showAlert(
                title: isZh ? "导入 prod.keys 失败" : "Import Failed",
                message: err
            )
            return
        }
        let savedPath = status.path ?? "~/.config/applook/prod.keys"
        statusLabel.stringValue = isZh
            ? "✓ 已校验并导入 prod.keys（\(status.appKeyCount) 组应用密钥）→ \(savedPath)"
            : "✓ Verified & imported prod.keys (\(status.appKeyCount) app keys) → \(savedPath)"
        if let cur = currentFileURL {
            previewFile(cur)
        }
    }

    /// 选择包含 Switch .nsp/.xci 的目录并批量预缓存官方封面与图集
    @objc private func precacheSwitchCoversDirectory() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.allowsMultipleSelection = false
        panel.message = isZh
            ? "选择要批量预缓存 Switch 封面与图集的文件夹"
            : "Select a folder containing Switch .nsp / .xci files to pre-cache covers"
        guard panel.runModal() == .OK, let dir = panel.url else { return }

        statusLabel.stringValue = isZh
            ? "正在扫描并预缓存 Switch 封面：\(dir.lastPathComponent)…"
            : "Pre-caching Switch covers in \(dir.lastPathComponent)…"

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let report = AppLookBridge.precacheSwitchDirectory(dir)
            if let r = report, r.cachedCount > 0 {
                // 批量预缓存新封面后异步刷新 Quick Look 缩略图缓存，让 Finder 立即显示新封面
                let proc = Process()
                proc.executableURL = URL(fileURLWithPath: "/usr/bin/qlmanage")
                proc.arguments = ["-r", "cache"]
                proc.standardOutput = Pipe()
                proc.standardError = Pipe()
                try? proc.run()
            }
            DispatchQueue.main.async {
                guard let self else { return }
                if let r = report {
                    NSWorkspace.shared.noteFileSystemChanged(dir.path)
                    self.statusLabel.stringValue = self.isZh
                        ? "✓ 已预缓存 \(r.cachedCount)/\(r.matchedTitles) 款 Switch 游戏封面（扫描 \(r.totalFiles) 个文件）"
                        : "✓ Pre-cached \(r.cachedCount)/\(r.matchedTitles) Switch titles (\(r.totalFiles) files)"
                    if let cur = self.currentFileURL {
                        self.previewFile(cur)
                    }
                } else {
                    self.statusLabel.stringValue = self.isZh ? "预缓存 Switch 封面失败" : "Switch cover pre-cache failed"
                }
            }
        }
    }

    @objc private func openExtensionSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.ExtensionsPreferences") {
            NSWorkspace.shared.open(url)
        }
    }

    @objc private func openAboutWindow() {
        if aboutWC == nil {
            aboutWC = AboutWindowController()
        }
        aboutWC?.showWindow(nil)
        aboutWC?.window?.center()
    }

    @objc private func openGitHubRepo() {
        if let url = URL(string: "https://github.com/lx8s8/applook") {
            NSWorkspace.shared.open(url)
        }
    }

    private func updateActionButtons(for url: URL?) {
        currentFileURL = url
        exportBtn.isEnabled = (url != nil)
        renameBtn.isEnabled = true
        let isApk = url.map {
            let n = $0.lastPathComponent.lowercased()
            return n.hasSuffix(".apk") || n.hasSuffix(".apk.1")
        } ?? false
        if detectedAdbPath == nil {
            detectedAdbPath = findAdbExecutable()
        }
        adbBtn.isHidden = !(isApk && detectedAdbPath != nil)
        adbBtn.isEnabled = true
    }

    // ---------- 规范重命名、批量重命名与撤销 ----------

    @objc private func showRenameMenu(_ sender: NSButton) {
        let s = L10n.s
        let menu = NSMenu()
        let singleItem = menu.addItem(
            withTitle: s.renameMenuSingle,
            action: #selector(renameCurrentFile),
            keyEquivalent: ""
        )
        singleItem.isEnabled = (currentFileURL != nil)
        menu.addItem(
            withTitle: s.renameMenuBatch,
            action: #selector(openBatchRenameWindow),
            keyEquivalent: ""
        )
        menu.addItem(.separator())
        menu.addItem(
            withTitle: s.renameMenuRevertLog,
            action: #selector(revertRenameLogFromMenu),
            keyEquivalent: ""
        )
        menu.popUp(positioning: nil, at: NSPoint(x: 0, y: sender.bounds.height + 4), in: sender)
    }

    @objc private func openBatchRenameWindow() {
        let initialDir = currentFileURL?.deletingLastPathComponent()
        if batchRenameWC == nil {
            batchRenameWC = BatchRenameWindowController(initialDirectory: initialDir)
        } else if let dir = initialDir {
            batchRenameWC?.syncDirectoryIfEmpty(dir)
        }
        batchRenameWC?.showWindow(nil)
        batchRenameWC?.window?.center()
    }

    @objc private func revertRenameLogFromMenu() {
        if batchRenameWC == nil {
            batchRenameWC = BatchRenameWindowController(initialDirectory: currentFileURL?.deletingLastPathComponent())
        }
        batchRenameWC?.revertFromLog()
    }

    @objc private func renameCurrentFile() {
        guard let url = currentFileURL else { return }
        let suggested = AppLookBridge.suggestFilename(for: url) ?? url.lastPathComponent

        let alert = NSAlert()
        alert.messageText = isZh ? "重命名文件" : "Rename Package"
        alert.informativeText = isZh
            ? "当前名称：\(url.lastPathComponent)\n输入新文件名："
            : "Current: \(url.lastPathComponent)\nReview or customize the new filename:"
        let input = NSTextField(frame: NSRect(x: 0, y: 0, width: 420, height: 24))
        input.stringValue = suggested
        alert.accessoryView = input
        alert.addButton(withTitle: isZh ? "确认重命名" : "Rename")
        alert.addButton(withTitle: isZh ? "取消" : "Cancel")

        guard alert.runModal() == .alertFirstButtonReturn else { return }
        let newName = input.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !newName.isEmpty, newName != url.lastPathComponent else { return }
        let dstURL = url.deletingLastPathComponent().appendingPathComponent(newName)
        if FileManager.default.fileExists(atPath: dstURL.path) {
            showAlert(
                title: isZh ? "重命名失败" : "Rename Failed",
                message: isZh ? "目标文件名已存在：\(newName)" : "Target file already exists: \(newName)"
            )
            return
        }
        do {
            try FileManager.default.moveItem(at: url, to: dstURL)
            lastRenamePair = (from: url, to: dstURL)
            undoRenameBtn.isHidden = false
            previewFile(dstURL)
            statusLabel.stringValue = (isZh ? "✓ 已重命名为：" : "✓ Renamed to: ") + newName
        } catch {
            showAlert(title: isZh ? "重命名失败" : "Rename Failed", message: error.localizedDescription)
        }
    }

    @objc private func undoLastRename() {
        guard let pair = lastRenamePair else { return }
        do {
            try FileManager.default.moveItem(at: pair.to, to: pair.from)
            lastRenamePair = nil
            undoRenameBtn.isHidden = true
            previewFile(pair.from)
            statusLabel.stringValue = (isZh ? "✓ 已撤销重命名：" : "✓ Restored: ") + pair.from.lastPathComponent
        } catch {
            showAlert(title: isZh ? "撤销失败" : "Undo Failed", message: error.localizedDescription)
        }
    }

    // ---------- 自动检测新版与下载更新 ----------

    private func checkUpdatesSilently() {
        UpdateManager.shared.checkForUpdates(manual: false) { [weak self] result in
            guard let self else { return }
            if case .available(let release) = result {
                self.latestRelease = release
                self.highlightUpdateButton(tag: release.tag)
            }
        }
    }

    @objc private func onUpdateButtonClicked() {
        if let release = latestRelease {
            openUpdateWindow(release)
        } else {
            checkUpdatesManually()
        }
    }

    @objc private func checkUpdatesManually() {
        updateBtn.isEnabled = false
        statusLabel.stringValue = isZh ? "正在检查 AppLook 新版本…" : "Checking for AppLook updates…"
        UpdateManager.shared.checkForUpdates(manual: true) { [weak self] result in
            guard let self else { return }
            self.updateBtn.isEnabled = true
            switch result {
            case .available(let release):
                self.latestRelease = release
                self.highlightUpdateButton(tag: release.tag)
                self.statusLabel.stringValue = self.isZh
                    ? "发现新版本 \(release.tag)"
                    : "Update available: \(release.tag)"
                self.openUpdateWindow(release)
            case .upToDate(let current, _):
                self.statusLabel.stringValue = self.isZh
                    ? "✓ 当前已是最新版本 (v\(current))"
                    : "✓ You're up to date (v\(current))"
                self.showAlert(
                    title: self.isZh ? "已是最新版本" : "Up to Date",
                    message: self.isZh
                        ? "当前安装的 AppLook v\(current) 已是最新版本。"
                        : "AppLook v\(current) is the latest version."
                )
            case .failed(let msg):
                self.statusLabel.stringValue = self.isZh ? "检查更新失败" : "Update check failed"
                self.showAlert(
                    title: self.isZh ? "检查更新失败" : "Update Check Failed",
                    message: msg
                )
            }
        }
    }

    private func highlightUpdateButton(tag: String) {
        updateBtn.title = isZh ? "⬆ 更新 \(tag)" : "⬆ Update \(tag)"
        updateBtn.bezelColor = .systemBlue
        updateBtn.contentTintColor = .white
    }

    private func openUpdateWindow(_ release: ReleaseInfo) {
        updateWC = UpdateWindowController(release: release)
        updateWC?.showWindow(nil)
        updateWC?.window?.center()
    }

    private func previewFile(_ url: URL) {
        let s = L10n.s
        let fileName = url.lastPathComponent
        loadGeneration += 1
        let gen = loadGeneration
        updateActionButtons(for: url)
        statusLabel.stringValue = "\(s.parsingPrefix)\(fileName)…"
        window.title = "\(fileName) · AppLook"

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let html = AppLookBridge.renderHTML(for: url)
            DispatchQueue.main.async {
                guard let self, self.loadGeneration == gen else { return }
                if let html {
                    self.statusLabel.stringValue = url.path
                    self.loadHTMLSmoothly(html)
                } else {
                    self.statusLabel.stringValue = "\(s.parseFailedPrefix)\(fileName)"
                    let errHtml = """
                    <!DOCTYPE html><html><head><meta charset="UTF-8"><meta name="color-scheme" content="light dark"><style>
                    body { font-family:-apple-system,"PingFang SC",sans-serif; padding:28px; color:#c62828; }
                    @media (prefers-color-scheme: dark) { body { background:#1c1d21; color:#f87171; } }
                    </style></head><body>
                    <h3>\(s.parseErrorTitle)</h3>
                    <p>\(fileName)</p>
                    <p style="opacity:0.75;font-size:12px;">\(s.pathLabel)\(url.path)</p>
                    </body></html>
                    """
                    self.loadHTMLSmoothly(errHtml)
                }
            }
        }
    }

    private func compareFiles(oldURL: URL, newURL: URL) {
        loadGeneration += 1
        let gen = loadGeneration
        updateActionButtons(for: newURL)
        let oldName = oldURL.lastPathComponent
        let newName = newURL.lastPathComponent
        statusLabel.stringValue = isZh
            ? "正在对比：\(oldName) → \(newName)…"
            : "Comparing \(oldName) → \(newName)…"
        window.title = "\(oldName) ↔ \(newName) · AppLook Diff"

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let html = AppLookBridge.diffHTML(oldURL: oldURL, newURL: newURL)
            DispatchQueue.main.async {
                guard let self, self.loadGeneration == gen else { return }
                if let html {
                    self.statusLabel.stringValue = "\(oldName)  →  \(newName)"
                    self.loadHTMLSmoothly(html)
                } else {
                    self.statusLabel.stringValue = self.isZh ? "对比解析失败" : "Diff Failed"
                }
            }
        }
    }

    private func showWelcomePage() {
        let s = L10n.s
        let html = """
        <!DOCTYPE html><html><head><meta charset="UTF-8"><meta name="color-scheme" content="light dark"><style>
        :root { --bg:#f4f5f7; --card:#fff; --text:#181a1f; --muted:#606774; --border:#d5dae2; --code:#eff1f5; }
        @media (prefers-color-scheme: dark) {
          :root { --bg:#1c1d21; --card:#23252b; --text:#eef0f4; --muted:#8f96a6; --border:#383b44; --code:#1c1e24; }
        }
        * { box-sizing:border-box; }
        html { color-scheme: light dark; background: var(--bg); }
        html, body { height:100%; margin:0; background:var(--bg); color:var(--text);
                     font-family:-apple-system,"PingFang SC",sans-serif; }
        body { display:flex; align-items:center; justify-content:center; padding:32px; }
        .drop-zone { width:100%; max-width:540px; background:var(--card); border:1.5px dashed var(--border);
                     border-radius:14px; padding:42px 32px; text-align:center; }
        h1 { margin:0 0 8px; font-size:18px; font-weight:600; }
        .hint { margin:0 0 18px; font-size:13px; color:var(--muted); }
        .exts { font-family:ui-monospace,Menlo,monospace; font-size:11.5px; color:var(--muted);
                background:var(--code); display:inline-block; padding:5px 12px; border-radius:6px; }
        </style></head><body>
        <div class="drop-zone">
          <h1>\(s.welcomeDropTitle)</h1>
          <p class="hint">\(s.welcomeDropDesc)</p>
          <div class="exts">.apk · .aab · .ipa · .hap · .deb · .pkg · .nsp · .xci · .ffpfsc · .iso · .msix</div>
        </div>
        </body></html>
        """
        webView.loadHTMLString(html, baseURL: nil)
    }
}

/// 支持单文件/双文件拖放的根视图容器（拖入 2 个包自动触发 Diff 对比）
private final class DropContainerView: NSView {
    private let onDrop: ([URL]) -> Void

    init(frame: NSRect, onDrop: @escaping ([URL]) -> Void) {
        self.onDrop = onDrop
        super.init(frame: frame)
        registerForDraggedTypes([.fileURL])
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation {
        .copy
    }

    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        guard let urls = sender.draggingPasteboard.readObjects(forClasses: [NSURL.self]) as? [URL],
              !urls.isEmpty
        else { return false }
        onDrop(urls)
        return true
    }
}

/// 原生关于弹窗：展示应用信息、版本号并支持一键跳转 GitHub 仓库
private final class AboutWindowController: NSWindowController {
    private static let repoURL = URL(string: "https://github.com/lx8s8/applook")!

    init() {
        let win = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 340, height: 248),
            styleMask: [.titled, .closable],
            backing: .buffered,
            defer: false
        )
        win.title = L10n.s.menuAbout
        super.init(window: win)
        buildUI()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    private func buildUI() {
        guard let contentView = window?.contentView else { return }
        let s = L10n.s

        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .centerX
        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false

        let iconView = NSImageView()
        iconView.image = NSApp.applicationIconImage
        iconView.imageScaling = .scaleProportionallyUpOrDown
        iconView.translatesAutoresizingMaskIntoConstraints = false
        iconView.widthAnchor.constraint(equalToConstant: 64).isActive = true
        iconView.heightAnchor.constraint(equalToConstant: 64).isActive = true

        let titleLbl = NSTextField(labelWithString: "AppLook")
        titleLbl.font = .boldSystemFont(ofSize: 17)

        let verLbl = NSTextField(labelWithString: "v\(UpdateManager.shared.currentVersion) · MIT License")
        verLbl.font = .systemFont(ofSize: 12)
        verLbl.textColor = .secondaryLabelColor

        let descLbl = NSTextField(labelWithString: s.aboutSubtitle)
        descLbl.font = .systemFont(ofSize: 12.5)
        descLbl.textColor = .secondaryLabelColor
        descLbl.alignment = .center

        let linkBtn = NSButton(title: "github.com/lx8s8/applook", target: self, action: #selector(openGitHub))
        linkBtn.isBordered = false
        linkBtn.font = .monospacedSystemFont(ofSize: 11.5, weight: .regular)
        linkBtn.contentTintColor = .linkColor

        let btnRow = NSStackView()
        btnRow.orientation = .horizontal
        btnRow.spacing = 10

        let ghBtn = NSButton(title: s.aboutOpenGitHub, target: self, action: #selector(openGitHub))
        ghBtn.bezelStyle = .rounded
        ghBtn.keyEquivalent = "\r"

        let closeBtn = NSButton(title: s.aboutClose, target: self, action: #selector(closeSelf))
        closeBtn.bezelStyle = .rounded
        closeBtn.keyEquivalent = "\u{1b}"

        btnRow.addArrangedSubview(ghBtn)
        btnRow.addArrangedSubview(closeBtn)

        stack.addArrangedSubview(iconView)
        stack.addArrangedSubview(titleLbl)
        stack.addArrangedSubview(verLbl)
        stack.addArrangedSubview(descLbl)
        stack.addArrangedSubview(linkBtn)
        stack.setCustomSpacing(14, after: linkBtn)
        stack.addArrangedSubview(btnRow)

        contentView.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.centerXAnchor.constraint(equalTo: contentView.centerXAnchor),
            stack.centerYAnchor.constraint(equalTo: contentView.centerYAnchor),
            stack.leadingAnchor.constraint(greaterThanOrEqualTo: contentView.leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(lessThanOrEqualTo: contentView.trailingAnchor, constant: -20),
        ])
    }

    @objc private func openGitHub() {
        NSWorkspace.shared.open(Self.repoURL)
    }

    @objc private func closeSelf() {
        close()
    }
}
