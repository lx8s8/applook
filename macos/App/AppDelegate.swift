import AppKit
import WebKit

/// 宿主应用入口：负责向 macOS 注册 Quick Look 预览与缩略图扩展，并提供拖放测试界面
@main
final class AppDelegate: NSObject, NSApplicationDelegate {
    private var window: NSWindow!
    private var webView: WKWebView!
    private var statusLabel: NSTextField!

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
        showWelcomePage()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    private func buildMainMenu() {
        let mainMenu = NSMenu()
        let appMenuItem = NSMenuItem()
        mainMenu.addItem(appMenuItem)
        let appMenu = NSMenu()
        appMenu.addItem(
            withTitle: "退出 AppLook",
            action: #selector(NSApplication.terminate(_:)),
            keyEquivalent: "q"
        )
        appMenuItem.submenu = appMenu
        NSApp.mainMenu = mainMenu
    }

    private func buildWindow() {
        let contentRect = NSRect(x: 0, y: 0, width: 780, height: 680)
        window = NSWindow(
            contentRect: contentRect,
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = "AppLook · 跨平台应用包快速预览"
        window.center()

        let root = DropContainerView(frame: contentRect) { [weak self] url in
            self?.previewFile(url)
        }
        root.autoresizingMask = [.width, .height]

        // 顶部操作栏
        let toolbar = NSStackView()
        toolbar.orientation = .horizontal
        toolbar.spacing = 10
        toolbar.alignment = .centerY
        toolbar.translatesAutoresizingMaskIntoConstraints = false

        let openFileBtn = NSButton(title: "选择应用包预览…", target: self, action: #selector(chooseFile))
        openFileBtn.bezelStyle = .rounded

        let openExtBtn = NSButton(
            title: "打开系统 Quick Look 扩展设置",
            target: self,
            action: #selector(openExtensionSettings)
        )
        openExtBtn.bezelStyle = .rounded

        statusLabel = NSTextField(labelWithString: "拖拽 .apk / .aab / .ipa / .hap / .msix 到窗口可实时预览")
        statusLabel.textColor = .secondaryLabelColor
        statusLabel.lineBreakMode = .byTruncatingMiddle
        statusLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)

        toolbar.addArrangedSubview(openFileBtn)
        toolbar.addArrangedSubview(openExtBtn)
        toolbar.addArrangedSubview(statusLabel)

        let config = WKWebViewConfiguration()
        webView = WKWebView(frame: .zero, configuration: config)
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
        panel.message = "选择需要测试预览的应用安装包"
        if panel.runModal() == .OK, let url = panel.url {
            previewFile(url)
        }
    }

    @objc private func openExtensionSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.ExtensionsPreferences") {
            NSWorkspace.shared.open(url)
        }
    }

    private func previewFile(_ url: URL) {
        statusLabel.stringValue = url.lastPathComponent
        if let html = AppLookBridge.renderHTML(for: url) {
            webView.loadHTMLString(html, baseURL: nil)
        } else {
            let errHtml = """
            <html><body style="font-family:-apple-system;padding:24px;">
            <h3>无法解析该文件</h3>
            <p>\(url.lastPathComponent)</p>
            </body></html>
            """
            webView.loadHTMLString(errHtml, baseURL: nil)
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
        h2 { margin:0 0 8px; font-size:14px; color:var(--muted); text-transform:uppercase; }
        code { background:var(--code); padding:2px 6px; border-radius:5px; font-size:12px; }
        .tags { display:flex; flex-wrap:wrap; gap:6px; margin-top:8px; }
        .tag { background:var(--code); border:1px solid var(--border); padding:3px 9px; border-radius:999px; font-size:12px; font-weight:600; }
        </style></head><body>
        <div class="card">
          <h1>AppLook 已就绪</h1>
          <p>启动本应用即可向 macOS 注册 Quick Look 预览与缩略图扩展。启用后，在 <strong>RustyFiles</strong> 和 <strong>Finder</strong> 中选中应用包按 <code>空格键</code> 即可直接预览。</p>
          <p><strong>首次启用步骤：</strong>点击上方「打开系统 Quick Look 扩展设置」→ 在「快速查看」中勾选 <code>AppLook Preview</code> 与 <code>AppLook Thumbnail</code>。</p>
        </div>
        <div class="card">
          <h2>支持的应用包格式</h2>
          <div class="tags">
            <span class="tag">.apk / .apk.1</span>
            <span class="tag">.aab</span>
            <span class="tag">.apkm</span>
            <span class="tag">.apks</span>
            <span class="tag">.xapk</span>
            <span class="tag">.ipa</span>
            <span class="tag">.tipa</span>
            <span class="tag">.xcarchive</span>
            <span class="tag">.appex</span>
            <span class="tag">.mobileprovision</span>
            <span class="tag">.hap / .hap.1</span>
            <span class="tag">.msix / .appx</span>
            <span class="tag">.msixbundle / .appxbundle</span>
            <span class="tag">.nupkg</span>
          </div>
        </div>
        <div class="card">
          <h2>即时测试</h2>
          <p>直接把任意安装包拖入此窗口，或点击左上角按钮选择文件，即可实时查看与 Quick Look 完全一致的渲染结果。</p>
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
