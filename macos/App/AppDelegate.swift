import AppKit
import UniformTypeIdentifiers
import WebKit

/// 宿主应用入口：支持单包预览、双包 Diff 对比、导出 PNG/Markdown/JSON、一键 ADB 安装与系统文件关联管理
@main
final class AppDelegate: NSObject, NSApplicationDelegate, WKNavigationDelegate {
    private var window: NSWindow!
    private var webView: WKWebView!
    private var statusLabel: NSTextField!
    private var exportBtn: NSButton!
    private var adbBtn: NSButton!
    private var associationWC: FileAssociationWindowController?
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
            withTitle: s.menuFileAssoc,
            action: #selector(openFileAssociations),
            keyEquivalent: ","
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
            withTitle: isZh ? "对比两个应用包…" : "Compare Two Packages…",
            action: #selector(chooseDiffFile),
            keyEquivalent: "d"
        )
        fileMenu.addItem(.separator())
        fileMenu.addItem(
            withTitle: isZh ? "导出 PNG 图标…" : "Export PNG Icon…",
            action: #selector(exportIconPNG),
            keyEquivalent: "i"
        )
        fileMenu.addItem(
            withTitle: isZh ? "导出 Markdown 审计报告…" : "Export Markdown Report…",
            action: #selector(exportMarkdownReport),
            keyEquivalent: "e"
        )
        fileMenu.addItem(
            withTitle: isZh ? "导出 JSON 数据…" : "Export JSON…",
            action: #selector(exportJSONReport),
            keyEquivalent: "j"
        )
        fileMenuItem.submenu = fileMenu

        NSApp.mainMenu = mainMenu
    }

    private func buildWindow() {
        let s = L10n.s
        let contentRect = NSRect(x: 0, y: 0, width: 920, height: 760)
        window = NSWindow(
            contentRect: contentRect,
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = s.windowTitle
        window.minSize = NSSize(width: 680, height: 480)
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
            title: isZh ? "对比…" : "Diff…",
            target: self,
            action: #selector(chooseDiffFile)
        )
        diffBtn.bezelStyle = .rounded

        exportBtn = NSButton(
            title: isZh ? "导出 ▾" : "Export ▾",
            target: self,
            action: #selector(showExportMenu(_:))
        )
        exportBtn.bezelStyle = .rounded
        exportBtn.isEnabled = false

        adbBtn = NSButton(
            title: isZh ? "ADB 安装" : "ADB Install",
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

        statusLabel = NSTextField(labelWithString: s.statusIdle)
        statusLabel.textColor = .secondaryLabelColor
        statusLabel.lineBreakMode = .byTruncatingMiddle
        statusLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)

        toolbar.addArrangedSubview(openFileBtn)
        toolbar.addArrangedSubview(diffBtn)
        toolbar.addArrangedSubview(exportBtn)
        toolbar.addArrangedSubview(adbBtn)
        toolbar.addArrangedSubview(assocBtn)
        toolbar.addArrangedSubview(openExtBtn)
        toolbar.addArrangedSubview(statusLabel)

        let config = WKWebViewConfiguration()
        webView = WKWebView(frame: .zero, configuration: config)
        webView.navigationDelegate = self
        webView.translatesAutoresizingMaskIntoConstraints = false

        root.addSubview(toolbar)
        root.addSubview(webView)

        NSLayoutConstraint.activate([
            toolbar.topAnchor.constraint(equalTo: root.topAnchor, constant: 12),
            toolbar.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 14),
            toolbar.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -14),

            webView.topAnchor.constraint(equalTo: toolbar.bottomAnchor, constant: 10),
            webView.leadingAnchor.constraint(equalTo: root.leadingAnchor),
            webView.trailingAnchor.constraint(equalTo: root.trailingAnchor),
            webView.bottomAnchor.constraint(equalTo: root.bottomAnchor),
        ])

        window.contentView = root
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    @objc private func chooseFile() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = false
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
                ? "选择另一个应用包与「\(base.lastPathComponent)」进行 Diff 对比"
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
                ? "按住 ⌘ 同时选择两个应用包（旧包 vs 新包）进行对比"
                : "Hold ⌘ and select two packages (Old vs New) to compare"
            if panel.runModal() == .OK, panel.urls.count >= 2 {
                compareFiles(oldURL: panel.urls[0], newURL: panel.urls[1])
            }
        }
    }

    @objc private func showExportMenu(_ sender: NSButton) {
        let menu = NSMenu()
        menu.addItem(
            withTitle: isZh ? "导出高清图标 (.png)" : "Export Icon (.png)",
            action: #selector(exportIconPNG),
            keyEquivalent: ""
        )
        menu.addItem(
            withTitle: isZh ? "导出审计报告 (.md)" : "Export Audit Report (.md)",
            action: #selector(exportMarkdownReport),
            keyEquivalent: ""
        )
        menu.addItem(
            withTitle: isZh ? "导出结构化数据 (.json)" : "Export Raw Data (.json)",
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

    @objc private func openExtensionSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.ExtensionsPreferences") {
            NSWorkspace.shared.open(url)
        }
    }

    private func updateActionButtons(for url: URL?) {
        currentFileURL = url
        exportBtn.isEnabled = (url != nil)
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

    private func previewFile(_ url: URL) {
        let s = L10n.s
        let fileName = url.lastPathComponent
        updateActionButtons(for: url)
        statusLabel.stringValue = "\(s.parsingPrefix)\(fileName)…"
        window.title = "\(fileName) · AppLook"

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let html = AppLookBridge.renderHTML(for: url)
            DispatchQueue.main.async {
                guard let self else { return }
                if let html {
                    self.statusLabel.stringValue = url.path
                    self.webView.loadHTMLString(html, baseURL: nil)
                } else {
                    self.statusLabel.stringValue = "\(s.parseFailedPrefix)\(fileName)"
                    let errHtml = """
                    <!DOCTYPE html><html><head><meta charset="UTF-8"><style>
                    body { font-family:-apple-system,"PingFang SC",sans-serif; padding:28px; color:#c62828; }
                    @media (prefers-color-scheme: dark) { body { background:#1c1d21; color:#f87171; } }
                    </style></head><body>
                    <h3>\(s.parseErrorTitle)</h3>
                    <p>\(fileName)</p>
                    <p style="opacity:0.75;font-size:12px;">\(s.pathLabel)\(url.path)</p>
                    </body></html>
                    """
                    self.webView.loadHTMLString(errHtml, baseURL: nil)
                }
            }
        }
    }

    private func compareFiles(oldURL: URL, newURL: URL) {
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
                guard let self else { return }
                if let html {
                    self.statusLabel.stringValue = "\(oldName)  →  \(newName)"
                    self.webView.loadHTMLString(html, baseURL: nil)
                } else {
                    self.statusLabel.stringValue = self.isZh ? "对比解析失败" : "Diff Failed"
                }
            }
        }
    }

    private func showWelcomePage() {
        let s = L10n.s
        let html = """
        <!DOCTYPE html><html><head><meta charset="UTF-8"><style>
        :root { --bg:#f4f5f7; --card:#fff; --text:#181a1f; --muted:#606774; --border:#e2e5ea; --code:#eff1f5; }
        @media (prefers-color-scheme: dark) {
          :root { --bg:#1c1d21; --card:#26282e; --text:#eef0f4; --muted:#9da4b2; --border:#383b44; --code:#1e2026; }
        }
        body { margin:0; padding:24px; background:var(--bg); color:var(--text);
               font-family:-apple-system,"PingFang SC",sans-serif; font-size:13.5px; line-height:1.6; }
        .card { background:var(--card); border:1px solid var(--border); border-radius:12px; padding:18px; margin-bottom:14px; }
        h1 { margin:0 0 8px; font-size:20px; }
        h2 { margin:0 0 8px; font-size:13px; color:var(--muted); text-transform:uppercase; }
        code { background:var(--code); padding:2px 6px; border-radius:5px; font-size:12px; }
        ul { margin:6px 0 0; padding-left:20px; }
        </style></head><body>
        <div class="card">
          <h1>\(s.welcomeReady)</h1>
          <p>\(s.welcomeIntro)</p>
          <ul>
            <li>\(s.welcomeBulletAssoc)</li>
            <li>\(s.welcomeBulletExt)</li>
          </ul>
        </div>
        <div class="card">
          <h2>\(s.welcomeFeaturesTitle)</h2>
          <ul>
            <li>\(s.welcomeAndroid)</li>
            <li>\(s.welcomeApple)</li>
            <li>\(s.welcomeOther)</li>
          </ul>
        </div>
        <div class="card">
          <h2>\(s.welcomeDropTitle)</h2>
          <p>\(s.welcomeDropDesc)</p>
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
