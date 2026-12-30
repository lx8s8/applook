import AppKit
import Foundation
import UniformTypeIdentifiers

/// 支持系统默认打开方式关联的格式条目
struct AssociableFormat {
    let ext: String
    let group: String
    let title: String
    let fallbackUTIs: [String]
    let isMobileDefault: Bool
}

/// macOS 默认打开方式管理器：基于 NSWorkspace.setDefaultApplication，并自动备份原默认程序支持还原
enum FileAssociationManager {
    private static let backupDefaultsKey = "AppLook.PreviousDefaultHandlers"

    static let allFormats: [AssociableFormat] = [
        // Android
        AssociableFormat(ext: "apk", group: "Android", title: ".apk (Android 安装包)", fallbackUTIs: ["com.google.android.apk", "public.archive.apk"], isMobileDefault: true),
        AssociableFormat(ext: "aab", group: "Android", title: ".aab (Android App Bundle)", fallbackUTIs: ["com.google.android.aab"], isMobileDefault: true),
        AssociableFormat(ext: "apkm", group: "Android", title: ".apkm (APKMirror 分包)", fallbackUTIs: ["com.applook.android.apkm"], isMobileDefault: true),
        AssociableFormat(ext: "apks", group: "Android", title: ".apks (Split APKs)", fallbackUTIs: ["com.applook.android.apks"], isMobileDefault: true),
        AssociableFormat(ext: "xapk", group: "Android", title: ".xapk (XAPK 整合包)", fallbackUTIs: ["com.applook.android.xapk"], isMobileDefault: true),
        AssociableFormat(ext: "aar", group: "Android", title: ".aar (Android Library 归档)", fallbackUTIs: ["com.google.android.aar"], isMobileDefault: false),

        // Apple
        AssociableFormat(ext: "ipa", group: "Apple", title: ".ipa (iOS 安装包)", fallbackUTIs: ["com.apple.itunes.ipa"], isMobileDefault: true),
        AssociableFormat(ext: "tipa", group: "Apple", title: ".tipa (TrollStore iOS 包)", fallbackUTIs: ["com.opa334.trollstore.tipa"], isMobileDefault: true),
        AssociableFormat(ext: "mobileprovision", group: "Apple", title: ".mobileprovision (描述文件)", fallbackUTIs: ["com.apple.mobileprovision"], isMobileDefault: false),
        AssociableFormat(ext: "provisionprofile", group: "Apple", title: ".provisionprofile (macOS 描述文件)", fallbackUTIs: ["com.apple.provisionprofile"], isMobileDefault: false),
        AssociableFormat(ext: "xcarchive", group: "Apple", title: ".xcarchive (Xcode 归档)", fallbackUTIs: ["com.apple.xcode.archive"], isMobileDefault: false),

        // HarmonyOS
        AssociableFormat(ext: "hap", group: "HarmonyOS", title: ".hap (鸿蒙应用包)", fallbackUTIs: ["com.huawei.harmonyos.hap"], isMobileDefault: true),
        AssociableFormat(ext: "hsp", group: "HarmonyOS", title: ".hsp (鸿蒙动态共享包)", fallbackUTIs: ["com.huawei.harmonyos.hsp"], isMobileDefault: false),

        // Developer / Installer
        AssociableFormat(ext: "deb", group: "Developer / Installer", title: ".deb (Debian / iOS Tweak 包)", fallbackUTIs: ["org.debian.deb-archive"], isMobileDefault: false),
        AssociableFormat(ext: "pkg", group: "Developer / Installer", title: ".pkg (macOS 安装包 / PS3·PS4·PS5 游戏包)", fallbackUTIs: ["com.apple.installer-package-archive"], isMobileDefault: false),

        // Console Games (PlayStation / Switch / Xbox)
        AssociableFormat(ext: "nsp", group: "Console Games", title: ".nsp (Nintendo Switch 安装包)", fallbackUTIs: ["com.applook.game.nsp"], isMobileDefault: false),
        AssociableFormat(ext: "xci", group: "Console Games", title: ".xci (Nintendo Switch 卡带镜像)", fallbackUTIs: ["com.applook.game.xci"], isMobileDefault: false),
        AssociableFormat(ext: "exfat", group: "Console Games", title: ".exfat (PS5 exFAT 游戏镜像)", fallbackUTIs: ["com.applook.game.exfat"], isMobileDefault: false),
        AssociableFormat(ext: "ffpfsc", group: "Console Games", title: ".ffpfsc (PS5 压缩游戏镜像)", fallbackUTIs: ["com.applook.game.ffpfsc"], isMobileDefault: false),
        AssociableFormat(ext: "xex", group: "Console Games", title: ".xex (Xbox 360 可执行文件)", fallbackUTIs: ["com.applook.game.xex"], isMobileDefault: false),

        // Windows & Packages
        AssociableFormat(ext: "msix", group: "Windows / 包", title: ".msix (Windows 应用包)", fallbackUTIs: ["com.microsoft.windows.msix"], isMobileDefault: false),
        AssociableFormat(ext: "appx", group: "Windows / 包", title: ".appx (Windows 应用包)", fallbackUTIs: ["com.microsoft.windows.appx"], isMobileDefault: false),
        AssociableFormat(ext: "msixbundle", group: "Windows / 包", title: ".msixbundle (Windows 包集合)", fallbackUTIs: ["com.microsoft.windows.msixbundle"], isMobileDefault: false),
        AssociableFormat(ext: "appxbundle", group: "Windows / 包", title: ".appxbundle (Windows 包集合)", fallbackUTIs: ["com.microsoft.windows.appxbundle"], isMobileDefault: false),
        AssociableFormat(ext: "nupkg", group: "Windows / 包", title: ".nupkg (NuGet 包)", fallbackUTIs: ["org.nuget.nupkg"], isMobileDefault: false),
    ]

    /// 解析当前系统对该扩展名生效的全部候选 UTType
    static func contentTypes(for format: AssociableFormat) -> [UTType] {
        var result: [UTType] = []
        if let primary = UTType(filenameExtension: format.ext) {
            result.append(primary)
        }
        for id in format.fallbackUTIs {
            if let ut = UTType(id), !result.contains(ut) {
                result.append(ut)
            }
        }
        return result
    }

    /// 查询扩展名当前关联的默认打开应用
    static func currentHandler(for format: AssociableFormat) -> (url: URL?, name: String, isSelf: Bool) {
        let selfBundleID = Bundle.main.bundleIdentifier
        let selfURL = Bundle.main.bundleURL.standardizedFileURL

        for ut in contentTypes(for: format) {
            if let appURL = NSWorkspace.shared.urlForApplication(toOpen: ut) {
                let isSelf = appURL.standardizedFileURL == selfURL
                    || Bundle(url: appURL)?.bundleIdentifier == selfBundleID
                let displayName = FileManager.default.displayName(atPath: appURL.path)
                    .replacingOccurrences(of: ".app", with: "")
                return (appURL, displayName, isSelf)
            }
        }
        return (nil, L10n.s.assocNotLinked, false)
    }

    /// 设置或取消某个格式与 AppLook.app 的默认打开方式关联
    static func apply(format: AssociableFormat, associateWithSelf: Bool) async -> String? {
        let types = contentTypes(for: format)
        guard !types.isEmpty else { return "无法解析 .\(format.ext) 的系统类型" }

        let selfURL = Bundle.main.bundleURL
        let current = currentHandler(for: format)

        if associateWithSelf {
            // 若当前关联的不是自己，则先备份原默认打开程序以便日后取消勾选时恢复
            if !current.isSelf, let prevURL = current.url {
                savePreviousHandler(ext: format.ext, appURL: prevURL)
            }
            var firstErr: String?
            for ut in types {
                do {
                    try await NSWorkspace.shared.setDefaultApplication(at: selfURL, toOpen: ut)
                } catch {
                    if firstErr == nil {
                        firstErr = error.localizedDescription
                    }
                }
            }
            return firstErr
        } else {
            // 仅当当前确实由 AppLook 接管时才执行恢复
            guard current.isSelf else { return nil }
            let restoreURL = loadPreviousHandler(ext: format.ext)
                ?? URL(fileURLWithPath: "/System/Library/CoreServices/Applications/Archive Utility.app")
            guard FileManager.default.fileExists(atPath: restoreURL.path) else { return nil }

            var firstErr: String?
            for ut in types {
                do {
                    try await NSWorkspace.shared.setDefaultApplication(at: restoreURL, toOpen: ut)
                } catch {
                    if firstErr == nil {
                        firstErr = error.localizedDescription
                    }
                }
            }
            return firstErr
        }
    }

    private static func savePreviousHandler(ext: String, appURL: URL) {
        var map = UserDefaults.standard.dictionary(forKey: backupDefaultsKey) as? [String: String] ?? [:]
        map[ext] = appURL.path
        UserDefaults.standard.set(map, forKey: backupDefaultsKey)
    }

    private static func loadPreviousHandler(ext: String) -> URL? {
        let map = UserDefaults.standard.dictionary(forKey: backupDefaultsKey) as? [String: String]
        guard let path = map?[ext] else { return nil }
        return URL(fileURLWithPath: path)
    }
}

/// 系统默认打开方式勾选配置弹窗
final class FileAssociationWindowController: NSWindowController {
    private var checkboxes: [(format: AssociableFormat, button: NSButton, statusLabel: NSTextField)] = []
    private let summaryLabel = NSTextField(labelWithString: L10n.s.assocSummary)

    init() {
        let win = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 540, height: 560),
            styleMask: [.titled, .closable, .resizable],
            backing: .buffered,
            defer: false
        )
        win.title = L10n.s.assocWindowTitle
        win.minSize = NSSize(width: 480, height: 420)
        super.init(window: win)
        buildUI()
        refreshStates()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    private func buildUI() {
        guard let contentView = window?.contentView else { return }

        summaryLabel.textColor = .secondaryLabelColor
        summaryLabel.font = .systemFont(ofSize: 12)
        summaryLabel.translatesAutoresizingMaskIntoConstraints = false

        // 顶部快捷选择栏
        let quickBar = NSStackView()
        quickBar.orientation = .horizontal
        quickBar.spacing = 8
        quickBar.translatesAutoresizingMaskIntoConstraints = false

        let s = L10n.s
        let btnMobile = NSButton(title: s.assocBtnMobile, target: self, action: #selector(selectMobileOnly))
        btnMobile.bezelStyle = .rounded
        let btnAll = NSButton(title: s.assocBtnAll, target: self, action: #selector(selectAllFormats))
        btnAll.bezelStyle = .rounded
        let btnNone = NSButton(title: s.assocBtnNone, target: self, action: #selector(selectNone))
        btnNone.bezelStyle = .rounded
        quickBar.addArrangedSubview(btnMobile)
        quickBar.addArrangedSubview(btnAll)
        quickBar.addArrangedSubview(btnNone)

        // 滚动勾选清单
        let scrollView = NSScrollView()
        scrollView.hasVerticalScroller = true
        scrollView.borderType = .bezelBorder
        scrollView.translatesAutoresizingMaskIntoConstraints = false

        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 8
        stack.edgeInsets = NSEdgeInsets(top: 12, left: 14, bottom: 12, right: 14)
        stack.translatesAutoresizingMaskIntoConstraints = false

        var lastGroup = ""
        for fmt in FileAssociationManager.allFormats {
            if fmt.group != lastGroup {
                lastGroup = fmt.group
                let header = NSTextField(labelWithString: fmt.group)
                header.font = .boldSystemFont(ofSize: 12)
                header.textColor = .secondaryLabelColor
                if !stack.arrangedSubviews.isEmpty {
                    let spacer = NSView(frame: NSRect(x: 0, y: 0, width: 1, height: 6))
                    spacer.heightAnchor.constraint(equalToConstant: 6).isActive = true
                    stack.addArrangedSubview(spacer)
                }
                stack.addArrangedSubview(header)
            }

            let row = NSStackView()
            row.orientation = .horizontal
            row.alignment = .centerY
            row.distribution = .fill
            row.translatesAutoresizingMaskIntoConstraints = false

            let check = NSButton(checkboxWithTitle: fmt.title, target: nil, action: nil)
            check.font = .systemFont(ofSize: 13)

            let status = NSTextField(labelWithString: "")
            status.font = .systemFont(ofSize: 11.5)
            status.alignment = .right
            status.textColor = .secondaryLabelColor

            row.addArrangedSubview(check)
            row.addArrangedSubview(NSView())
            row.addArrangedSubview(status)
            stack.addArrangedSubview(row)
            row.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -28).isActive = true

            checkboxes.append((fmt, check, status))
        }

        let docView = FlippedView()
        docView.translatesAutoresizingMaskIntoConstraints = false
        docView.addSubview(stack)
        scrollView.documentView = docView

        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: docView.topAnchor),
            stack.leadingAnchor.constraint(equalTo: docView.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: docView.trailingAnchor),
            stack.bottomAnchor.constraint(equalTo: docView.bottomAnchor),
            docView.widthAnchor.constraint(equalTo: scrollView.contentView.widthAnchor),
        ])

        // 底部操作按钮
        let footer = NSStackView()
        footer.orientation = .horizontal
        footer.spacing = 10
        footer.translatesAutoresizingMaskIntoConstraints = false

        let btnRefresh = NSButton(title: s.assocBtnRefresh, target: self, action: #selector(refreshStates))
        btnRefresh.bezelStyle = .rounded
        let btnApply = NSButton(title: s.assocBtnApply, target: self, action: #selector(applyChanges))
        btnApply.bezelStyle = .rounded
        btnApply.keyEquivalent = "\r"

        footer.addArrangedSubview(btnRefresh)
        footer.addArrangedSubview(NSView())
        footer.addArrangedSubview(btnApply)

        contentView.addSubview(summaryLabel)
        contentView.addSubview(quickBar)
        contentView.addSubview(scrollView)
        contentView.addSubview(footer)

        NSLayoutConstraint.activate([
            summaryLabel.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 14),
            summaryLabel.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            summaryLabel.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),

            quickBar.topAnchor.constraint(equalTo: summaryLabel.bottomAnchor, constant: 10),
            quickBar.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),

            scrollView.topAnchor.constraint(equalTo: quickBar.bottomAnchor, constant: 10),
            scrollView.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            scrollView.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            scrollView.bottomAnchor.constraint(equalTo: footer.topAnchor, constant: -12),

            footer.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            footer.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            footer.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -14),
        ])
    }

    @objc func refreshStates() {
        let s = L10n.s
        for item in checkboxes {
            let cur = FileAssociationManager.currentHandler(for: item.format)
            item.button.state = cur.isSelf ? .on : .off
            item.statusLabel.stringValue = cur.isSelf ? "✓ AppLook" : "\(s.assocCurrentPrefix)\(cur.name)"
            item.statusLabel.textColor = cur.isSelf ? .systemGreen : .secondaryLabelColor
        }
    }

    @objc private func selectMobileOnly() {
        for item in checkboxes {
            item.button.state = item.format.isMobileDefault ? .on : .off
        }
    }

    @objc private func selectAllFormats() {
        for item in checkboxes { item.button.state = .on }
    }

    @objc private func selectNone() {
        for item in checkboxes { item.button.state = .off }
    }

    @objc private func applyChanges() {
        let targets = checkboxes.map { ($0.format, $0.button.state == .on) }
        let isZh = L10n.current == .zhHans || L10n.current == .zhHant
        summaryLabel.stringValue = isZh ? "正在更新文件关联…" : "Updating file associations…"

        Task { @MainActor in
            var errors: [String] = []
            for (fmt, enabled) in targets {
                if let err = await FileAssociationManager.apply(format: fmt, associateWithSelf: enabled) {
                    errors.append(".\(fmt.ext): \(err)")
                }
            }
            refreshStates()
            if errors.isEmpty {
                summaryLabel.stringValue = L10n.s.assocAppliedOK
            } else {
                summaryLabel.stringValue = "\(L10n.s.assocPartialErrPrefix)\(errors.first ?? "")"
            }
        }
    }
}

private final class FlippedView: NSView {
    override var isFlipped: Bool { true }
}
