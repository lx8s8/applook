import AppKit
import WebKit

/// 宿主应用入口：支持双击/右键用 AppLook 打开应用包、勾选管理系统文件关联、注册 Quick Look 扩展
@main
final class AppDelegate: NSObject, NSApplicationDelegate, WKNavigationDelegate {
    private var window: NSWindow!
    private var webView: WKWebView!
    private var statusLabel: NSTextField!
    private var associationWC: FileAssociationWindowController?
    private var pendingOpenURL: URL?

    static func main() {
        let app = NSApplication.shared
        let delegate = AppDelegate()
        app.delegate = delegate
        app.setActivationPolicy(.regular)
        app.run()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        buildMainMenu()
        buildWindow()
        if let url = pendingOpenURL {
            pendingOpenURL = nil
            previewFile(url)
        } else {
            showWelcomePage()
        }
    }

    /// 接收通过系统双击、Finder/RustyFiles「打开方式 -> AppLook」传入的文件（现代多文件回调）
    func application(_ application: NSApplication, open urls: [URL]) {
        guard let first = urls.first else { return }
        handleIncomingFile(first)
    }

    /// 兼容传统单文件打开回调
    func application(_ sender: NSApplication, openFile filename: String) -> Bool {
        handleIncomingFile(URL(fileURLWithPath: filename))
        return true
    }

    private func handleIncomingFile(_ url: URL) {
        if window == nil || webView == nil {
            pendingOpenURL = url
        } else {
            previewFile(url)
            window.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
        }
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
        let mainMenu = NSMenu()
        let appMenuItem = NSMenuItem()
        mainMenu.addItem(appMenuItem)
        let appMenu = NSMenu()
        appMenu.addItem(
            withTitle: "系统文件关联设置…",
            action: #selector(openFileAssociations),
            keyEquivalent: ","
        )
        appMenu.addItem(.separator())
        appMenu.addItem(
            withTitle: "退出 AppLook",
            action: #selector(NSApplication.terminate(_:)),
            keyEquivalent: "q"
        )
        appMenuItem.submenu = appMenu

        let fileMenuItem = NSMenuItem()
        mainMenu.addItem(fileMenuItem)
        let fileMenu = NSMenu(title: "文件")
        fileMenu.addItem(
            withTitle: "打开应用包…",
            action: #selector(chooseFile),
            keyEquivalent: "o"
        )
        fileMenuItem.submenu = fileMenu

        NSApp.mainMenu = mainMenu
    }

    private func buildWindow() {
        let contentRect = NSRect(x: 0, y: 0, width: 880, height: 740)
        window = NSWindow(
            contentRect: contentRect,
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = "AppLook · 跨平台应用包快速预览与深度分析"
        window.minSize = NSSize(width: 640, height: 480)
        window.center()

        let root = DropContainerView(frame: contentRect) { [weak self] url in
            self?.previewFile(url)
        }
        root.autoresizingMask = [.width, .height]

        // 顶部操作栏
        let toolbar = NSStackView()
        toolbar.orientation = .horizontal
        toolbar.spacing = 8
        toolbar.alignment = .centerY
        toolbar.translatesAutoresizingMaskIntoConstraints = false

        let openFileBtn = NSButton(title: "打开应用包…", target: self, action: #selector(chooseFile))
        openFileBtn.bezelStyle = .rounded

        let assocBtn = NSButton(title: "文件关联设置…", target: self, action: #selector(openFileAssociations))
        assocBtn.bezelStyle = .rounded

        let openExtBtn = NSButton(
            title: "Quick Look 扩展设置",
            target: self,
            action: #selector(openExtensionSettings)
        )
        openExtBtn.bezelStyle = .rounded

        statusLabel = NSTextField(labelWithString: "支持双击关联打开或拖拽 .apk / .aab / .ipa / .hap / .msix 预览")
        statusLabel.textColor = .secondaryLabelColor
        statusLabel.lineBreakMode = .byTruncatingMiddle
        statusLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)

        toolbar.addArrangedSubview(openFileBtn)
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
        panel.allowsMultipleSelection = false
        panel.message = "选择需要预览与分析的应用安装包"
        if panel.runModal() == .OK, let url = panel.url {
            previewFile(url)
        }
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

    private func previewFile(_ url: URL) {
        let fileName = url.lastPathComponent
        statusLabel.stringValue = "正在解析：\(fileName)…"
        window.title = "\(fileName) · AppLook"

        // 后台线程解析大体积 APK/IPA，避免阻塞主线程界面响应
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let accessed = url.startAccessingSecurityScopedResource()
            defer {
                if accessed { url.stopAccessingSecurityScopedResource() }
            }
            let html = AppLookBridge.renderHTML(for: url)
            DispatchQueue.main.async {
                guard let self else { return }
                if let html {
                    self.statusLabel.stringValue = url.path
                    self.webView.loadHTMLString(html, baseURL: nil)
                } else {
                    self.statusLabel.stringValue = "解析失败：\(fileName)"
                    let errHtml = """
                    <!DOCTYPE html><html lang="zh-CN"><head><meta charset="UTF-8"><style>
                    body { font-family:-apple-system,"PingFang SC",sans-serif; padding:28px; color:#c62828; }
                    @media (prefers-color-scheme: dark) { body { background:#1c1d21; color:#f87171; } }
                    </style></head><body>
                    <h3>无法解析该应用包</h3>
                    <p>\(fileName)</p>
                    <p style="opacity:0.75;font-size:12px;">路径：\(url.path)</p>
                    </body></html>
                    """
                    self.webView.loadHTMLString(errHtml, baseURL: nil)
                }
            }
        }
    }

    private func showWelcomePage() {
        let html = """
        <!DOCTYPE html><html lang="zh-CN"><head><meta charset="UTF-8"><style>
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
          <h1>AppLook 已就绪</h1>
          <p>支持 <strong>空格 Quick Look 预览</strong>（在 <strong>RustyFiles</strong> 与 <strong>Finder</strong> 中通用）以及 <strong>双击关联打开</strong> 独立窗口查看。</p>
          <ul>
            <li>点击上方 <strong>「文件关联设置…」</strong> 可按需勾选默认用 AppLook 双击打开的应用包格式（自动备份原关联、随时恢复）。</li>
            <li>点击 <strong>「Quick Look 扩展设置」</strong> 可确认 <code>AppLook Preview</code> 与 <code>AppLook Thumbnail</code> 已启用。</li>
          </ul>
        </div>
        <div class="card">
          <h2>深度分析能力（参考 LibChecker + BinaryExplorer + QLAppBundle）</h2>
          <ul>
            <li><strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>：按 ABI 架构（<code>arm64-v8a</code> / <code>armeabi-v7a</code> / <code>x86_64</code> / <code>x86</code>）分类展示原生库 <code>.so</code> 与 ELF 16KB 页对齐体检、主流 SDK/框架/商业加固壳识别、四大组件明细与 <code>exported</code> 标注、MultiDex、AGP 版本、Kotlin/Compose/Xposed 特征与签名证书。</li>
            <li><strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>：Mach-O 真实架构/FairPlay 加密（砸壳检测）/PIE 安全体检、内嵌 Frameworks &amp; PlugIns 扫描、iOS 17+ <code>PrivacyInfo.xcprivacy</code> 隐私清单、CgBI PNG 图标解码、Provisioning Profile 与 Entitlements。</li>
            <li><strong>HarmonyOS &amp; Windows (.hap / .msix / .appx / .nupkg)</strong>：包元信息、权限、能力、架构与图标提取。</li>
          </ul>
        </div>
        <div class="card">
          <h2>即时预览</h2>
          <p>把任意应用包直接拖进本窗口，或双击已关联的安装包文件，即可立即查看完整体检报告。</p>
        </div>
        </body></html>
        """
        webView.loadHTMLString(html, baseURL: nil)
    }
}

/// 支持文件拖放的根视图容器
private final class DropContainerView: NSView {
    private let onDrop: (URL) -> Void

    init(frame: NSRect, onDrop: @escaping (URL) -> Void) {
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
              let first = urls.first
        else { return false }
        onDrop(first)
        return true
    }
}
