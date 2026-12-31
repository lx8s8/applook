import AppKit
import Foundation

/// GitHub Release 资产条目
struct ReleaseAsset {
    let name: String
    let downloadURL: URL
    let size: Int64
}

/// GitHub Release 版本信息
struct ReleaseInfo {
    let tag: String
    let name: String
    let body: String
    let htmlURL: URL
    let assets: [ReleaseAsset]
}

/// 更新检查结果
enum UpdateCheckResult {
    case available(ReleaseInfo)
    case upToDate(current: String, latest: String)
    case failed(String)
}

/// macOS 零三方依赖自更新引擎：
/// - 对接 GitHub Releases API（带 12h 自动静默节流与“跳过此版本”记忆）
/// - 自动下载 `AppLook-macOS-universal.zip` 与 `SHA256SUMS.txt` 并用 CryptoKit 严格校验 SHA-256
/// - 校验通过后启动独立更新脚本：等待退出 → 原子替换 App → 清除隔离属性 → 重注册 Quick Look 双扩展 → 自动重启
final class UpdateManager: NSObject, URLSessionDownloadDelegate {
    static let shared = UpdateManager()

    private let repo = "lx8s8/applook"
    private let lastCheckKey = "AppLook.Update.LastCheckTimestamp"
    private let skippedTagKey = "AppLook.Update.SkippedTag"
    private let autoCheckInterval: TimeInterval = 12 * 3600

    private var downloadContinuation: ((Result<URL, Error>) -> Void)?
    private var progressHandler: ((Double, Int64, Int64) -> Void)?
    private var activeSession: URLSession?

    /// 当前安装版本号（读取 Info.plist `CFBundleShortVersionString`）
    var currentVersion: String {
        (Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String) ?? "0.4.3"
    }

    var skippedTag: String? {
        get { UserDefaults.standard.string(forKey: skippedTagKey) }
        set { UserDefaults.standard.set(newValue, forKey: skippedTagKey) }
    }

    /// 后台检测是否有新版本（manual = false 时受 12h 节流与跳过版本约束；核心请求、JSON 解析与 SemVer 对比委托给 Rust 统一更新引擎）
    func checkForUpdates(manual: Bool, completion: @escaping (UpdateCheckResult) -> Void) {
        if !manual {
            let last = UserDefaults.standard.double(forKey: lastCheckKey)
            if last > 0 && Date().timeIntervalSince1970 - last < autoCheckInterval {
                return
            }
        }

        let curVer = currentVersion
        let targetRepo = repo
        DispatchQueue.global(qos: .utility).async { [weak self] in
            guard let self else { return }
            guard let res = AppLookBridge.checkUpdate(currentVersion: curVer, repo: targetRepo) else {
                DispatchQueue.main.async { completion(.failed("Update engine unavailable")) }
                return
            }
            guard res.ok, let tag = res.tag, !tag.isEmpty else {
                DispatchQueue.main.async { completion(.failed(res.error ?? "Update check failed")) }
                return
            }

            UserDefaults.standard.set(Date().timeIntervalSince1970, forKey: self.lastCheckKey)
            let htmlURL = res.htmlUrl.flatMap(URL.init(string:))
                ?? URL(string: "https://github.com/\(targetRepo)/releases/tag/\(tag)")!
            let assets: [ReleaseAsset] = res.assets.compactMap { a in
                guard let u = URL(string: a.downloadUrl) else { return nil }
                return ReleaseAsset(name: a.name, downloadURL: u, size: a.size)
            }
            let info = ReleaseInfo(
                tag: tag,
                name: res.name ?? tag,
                body: res.body ?? "",
                htmlURL: htmlURL,
                assets: assets
            )

            DispatchQueue.main.async {
                if res.hasUpdate {
                    if !manual && self.skippedTag == tag {
                        return
                    }
                    completion(.available(info))
                } else {
                    completion(.upToDate(current: curVer, latest: tag))
                }
            }
        }
    }

    /// 下载通用 ZIP、校验 SHA-256、解压并拉起脱离父进程的原地覆盖与重启脚本
    func downloadAndInstall(
        release: ReleaseInfo,
        onStatus: @escaping (String) -> Void,
        onProgress: @escaping (Double, Int64, Int64) -> Void,
        onError: @escaping (String) -> Void
    ) {
        let isZh = L10n.current == .zhHans || L10n.current == .zhHant
        guard let zipAsset = release.assets.first(where: {
            let n = $0.name.lowercased()
            return n.contains("macos") && n.hasSuffix(".zip")
        }) else {
            onError(isZh ? "未找到 macOS 更新包。" : "macOS update archive not found in this release.")
            return
        }

        let shaAsset = release.assets.first(where: { $0.name.uppercased() == "SHA256SUMS.TXT" })

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            guard let self else { return }
            let tmpDir = FileManager.default.temporaryDirectory
                .appendingPathComponent("applook_update_\(UUID().uuidString)", isDirectory: true)
            do {
                try FileManager.default.createDirectory(at: tmpDir, withIntermediateDirectories: true)
            } catch {
                DispatchQueue.main.async { onError(error.localizedDescription) }
                return
            }

            // 1. 拉取 SHA256SUMS.txt（若发布包含该校验文件）
            var shaSumsText: String?
            if let shaAsset {
                DispatchQueue.main.async {
                    onStatus(isZh ? "正在获取校验信息…" : "Fetching checksums…")
                }
                shaSumsText = try? String(contentsOf: shaAsset.downloadURL, encoding: .utf8)
            }

            // 2. 流式下载安装包并上报进度
            DispatchQueue.main.async {
                onStatus(isZh ? "正在下载 \(zipAsset.name)…" : "Downloading \(zipAsset.name)…")
            }
            let destZip = tmpDir.appendingPathComponent(zipAsset.name)
            self.downloadFile(from: zipAsset.downloadURL, to: destZip, progress: onProgress) { result in
                switch result {
                case .failure(let err):
                    try? FileManager.default.removeItem(at: tmpDir)
                    DispatchQueue.main.async { onError(err.localizedDescription) }
                case .success(let zipURL):
                    DispatchQueue.global(qos: .userInitiated).async {
                        // 3. 委托 Rust 统一流式 SHA-256 引擎校验安装包完整性
                        if let sums = shaSumsText {
                            DispatchQueue.main.async {
                                onStatus(isZh ? "正在校验安装包完整性…" : "Verifying checksum…")
                            }
                            let verified = AppLookBridge.verifyFileSha256Sums(
                                fileURL: zipURL,
                                assetName: zipAsset.name,
                                sumsText: sums
                            )
                            if verified?.ok != true {
                                try? FileManager.default.removeItem(at: tmpDir)
                                DispatchQueue.main.async {
                                    onError(
                                        verified?.error
                                            ?? (isZh ? "安装包完整性校验失败，已中止更新。" : "Checksum verification failed. Update aborted.")
                                    )
                                }
                                return
                            }
                        }

                        // 4. 解压并定位 AppLook.app
                        DispatchQueue.main.async {
                            onStatus(isZh ? "正在解压并准备替换安装…" : "Extracting update package…")
                        }
                        let unzipDir = tmpDir.appendingPathComponent("unzipped", isDirectory: true)
                        let ditto = Process()
                        ditto.executableURL = URL(fileURLWithPath: "/usr/bin/ditto")
                        ditto.arguments = ["-x", "-k", zipURL.path, unzipDir.path]
                        do {
                            try ditto.run()
                            ditto.waitUntilExit()
                        } catch {
                            try? FileManager.default.removeItem(at: tmpDir)
                            DispatchQueue.main.async { onError(error.localizedDescription) }
                            return
                        }
                        guard ditto.terminationStatus == 0,
                              let extractedApp = Self.findAppBundle(in: unzipDir)
                        else {
                            try? FileManager.default.removeItem(at: tmpDir)
                            DispatchQueue.main.async {
                                onError(isZh ? "解压更新包失败或未找到 AppLook.app。" : "Failed to extract AppLook.app from archive.")
                            }
                            return
                        }

                        // 5. 生成独立更新辅助脚本（等待退出 → 替换 .app → 清隔离 → 重注册双扩展 → 重启）
                        let targetApp = Self.resolveInstallTargetURL()
                        let pid = ProcessInfo.processInfo.processIdentifier
                        let scriptURL = tmpDir.appendingPathComponent("apply_update.sh")
                        let script = Self.buildInstallScript(
                            pid: pid,
                            srcAppPath: extractedApp.path,
                            dstAppPath: targetApp.path,
                            tmpDirPath: tmpDir.path
                        )
                        do {
                            try script.write(to: scriptURL, atomically: true, encoding: .utf8)
                            try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: scriptURL.path)

                            let runner = Process()
                            runner.executableURL = URL(fileURLWithPath: "/bin/bash")
                            runner.arguments = ["-c", "nohup /bin/bash \(Self.shellQuote(scriptURL.path)) >/dev/null 2>&1 &"]
                            try runner.run()
                            runner.waitUntilExit()

                            DispatchQueue.main.async {
                                onStatus(isZh ? "正在重启并完成升级…" : "Restarting to finish update…")
                                DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) {
                                    NSApp.terminate(nil)
                                }
                            }
                        } catch {
                            DispatchQueue.main.async { onError(error.localizedDescription) }
                        }
                    }
                }
            }
        }
    }

    /// 使用临时 URLSession 下载远程更新包并回传实时进度
    private func downloadFile(
        from url: URL,
        to destination: URL,
        progress: @escaping (Double, Int64, Int64) -> Void,
        completion: @escaping (Result<URL, Error>) -> Void
    ) {
        self.progressHandler = progress
        self.downloadContinuation = { result in
            switch result {
            case .failure(let e):
                completion(.failure(e))
            case .success(let tempLocation):
                do {
                    if FileManager.default.fileExists(atPath: destination.path) {
                        try FileManager.default.removeItem(at: destination)
                    }
                    try FileManager.default.moveItem(at: tempLocation, to: destination)
                    completion(.success(destination))
                } catch {
                    completion(.failure(error))
                }
            }
        }

        let cfg = URLSessionConfiguration.ephemeral
        cfg.timeoutIntervalForResource = 300
        let session = URLSession(configuration: cfg, delegate: self, delegateQueue: nil)
        self.activeSession = session
        var req = URLRequest(url: url)
        req.setValue("AppLook/\(currentVersion) macOS", forHTTPHeaderField: "User-Agent")
        session.downloadTask(with: req).resume()
    }

    func urlSession(
        _ session: URLSession,
        downloadTask: URLSessionDownloadTask,
        didWriteData bytesWritten: Int64,
        totalBytesWritten: Int64,
        totalBytesExpectedToWrite: Int64
    ) {
        let ratio = totalBytesExpectedToWrite > 0
            ? Double(totalBytesWritten) / Double(totalBytesExpectedToWrite)
            : 0
        DispatchQueue.main.async { [weak self] in
            self?.progressHandler?(ratio, totalBytesWritten, totalBytesExpectedToWrite)
        }
    }

    func urlSession(
        _ session: URLSession,
        downloadTask: URLSessionDownloadTask,
        didFinishDownloadingTo location: URL
    ) {
        let cb = downloadContinuation
        downloadContinuation = nil
        cb?(.success(location))
        session.finishTasksAndInvalidate()
        activeSession = nil
    }

    func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        guard let error else { return }
        let cb = downloadContinuation
        downloadContinuation = nil
        cb?(.failure(error))
        session.finishTasksAndInvalidate()
        activeSession = nil
    }

    // ---------- 辅助工具 ----------

    /// 确定替换安装目标路径（已位于 Applications 时原地覆盖，否则安装至 /Applications/AppLook.app）
    private static func resolveInstallTargetURL() -> URL {
        let running = Bundle.main.bundleURL.standardizedFileURL
        // 若正运行于 /Applications 或 ~/Applications 内则原地覆盖，否则默认安装至 /Applications/AppLook.app
        if running.path.hasPrefix("/Applications/") || running.path.contains("/Applications/") {
            return running
        }
        return URL(fileURLWithPath: "/Applications/AppLook.app")
    }

    /// 在解压目录中定位 AppLook.app 包路径
    private static func findAppBundle(in dir: URL) -> URL? {
        let direct = dir.appendingPathComponent("AppLook.app")
        if FileManager.default.fileExists(atPath: direct.path) {
            return direct
        }
        if let items = try? FileManager.default.contentsOfDirectory(at: dir, includingPropertiesForKeys: nil) {
            for item in items where item.pathExtension == "app" {
                return item
            }
            for item in items {
                let nested = item.appendingPathComponent("AppLook.app")
                if FileManager.default.fileExists(atPath: nested.path) {
                    return nested
                }
            }
        }
        return nil
    }

    /// 生成脱离父进程运行的更新安装脚本（等待退出、覆盖应用、重注册扩展并重启）
    private static func buildInstallScript(
        pid: Int32,
        srcAppPath: String,
        dstAppPath: String,
        tmpDirPath: String
    ) -> String {
        let srcQ = shellQuote(srcAppPath)
        let dstQ = shellQuote(dstAppPath)
        let tmpQ = shellQuote(tmpDirPath)
        let parentDir = URL(fileURLWithPath: dstAppPath).deletingLastPathComponent().path
        let parentQ = shellQuote(parentDir)
        let copyHelper = tmpDirPath + "/privileged_copy.sh"
        let copyHelperQ = shellQuote(copyHelper)
        return """
        #!/usr/bin/env bash
        set -euo pipefail
        for _ in $(seq 1 40); do
            if ! kill -0 \(pid) 2>/dev/null; then
                break
            fi
            sleep 0.25
        done
        if [[ -w \(parentQ) ]]; then
            rm -rf \(dstQ)
            cp -R \(srcQ) \(dstQ)
        else
            cat > \(copyHelperQ) <<'APPLOOK_EOF'
        #!/usr/bin/env bash
        set -euo pipefail
        rm -rf \(dstQ)
        cp -R \(srcQ) \(dstQ)
        APPLOOK_EOF
            chmod 700 \(copyHelperQ)
            /usr/bin/osascript -e 'on run argv' -e 'do shell script "/bin/bash " & quoted form of (item 1 of argv) with administrator privileges' -e 'end run' -- \(copyHelperQ)
        fi
        xattr -dr com.apple.quarantine \(dstQ) 2>/dev/null || true
        /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f -R -trusted \(dstQ) || true
        pluginkit -a \(shellQuote(dstAppPath + "/Contents/PlugIns/AppLookPreview.appex")) || true
        pluginkit -a \(shellQuote(dstAppPath + "/Contents/PlugIns/AppLookThumbnail.appex")) || true
        pluginkit -e use -i com.applook.AppLook.QLPreview || true
        pluginkit -e use -i com.applook.AppLook.QLThumbnail || true
        qlmanage -r >/dev/null 2>&1 || true
        qlmanage -r cache >/dev/null 2>&1 || true
        open \(dstQ)
        rm -rf \(tmpQ)
        """
    }

    /// 对 Shell 参数执行安全的单引号转义
    private static func shellQuote(_ s: String) -> String {
        "'" + s.replacingOccurrences(of: "'", with: "'\\''") + "'"
    }
}

/// 原生 macOS 更新详情与下载安装进度窗口
final class UpdateWindowController: NSWindowController {
    private let release: ReleaseInfo
    private let statusLabel = NSTextField(labelWithString: "")
    private let progressBar = NSProgressIndicator()
    private var downloadBtn: NSButton!
    private var skipBtn: NSButton!
    private var isZh: Bool { L10n.current == .zhHans || L10n.current == .zhHant }

    init(release: ReleaseInfo) {
        self.release = release
        let win = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 520, height: 390),
            styleMask: [.titled, .closable],
            backing: .buffered,
            defer: false
        )
        win.title = (L10n.current == .zhHans || L10n.current == .zhHant)
            ? "发现 AppLook 新版本 · \(release.tag)"
            : "Update Available · AppLook \(release.tag)"
        super.init(window: win)
        buildUI()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    private func buildUI() {
        guard let contentView = window?.contentView else { return }

        let heading = NSTextField(
            labelWithString: isZh
                ? "AppLook \(release.tag) 已发布（当前版本 v\(UpdateManager.shared.currentVersion)）"
                : "AppLook \(release.tag) is available (current: v\(UpdateManager.shared.currentVersion))"
        )
        heading.font = .boldSystemFont(ofSize: 15)
        heading.translatesAutoresizingMaskIntoConstraints = false

        let scroll = NSScrollView()
        scroll.hasVerticalScroller = true
        scroll.borderType = .bezelBorder
        scroll.translatesAutoresizingMaskIntoConstraints = false

        let notesView = NSTextView()
        notesView.isEditable = false
        notesView.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        notesView.textContainerInset = NSSize(width: 8, height: 8)
        notesView.string = release.body.isEmpty
            ? (isZh ? "本次版本包含新功能与问题修复。" : "This release includes new features and bug fixes.")
            : release.body
        scroll.documentView = notesView

        progressBar.isIndeterminate = false
        progressBar.minValue = 0
        progressBar.maxValue = 1
        progressBar.doubleValue = 0
        progressBar.isHidden = true
        progressBar.translatesAutoresizingMaskIntoConstraints = false

        statusLabel.font = .systemFont(ofSize: 12)
        statusLabel.textColor = .secondaryLabelColor
        statusLabel.stringValue = isZh
            ? "将自动下载安装包、校验完整性并重启应用。"
            : "Downloads update, verifies integrity, and relaunches automatically."
        statusLabel.translatesAutoresizingMaskIntoConstraints = false

        let btnRow = NSStackView()
        btnRow.orientation = .horizontal
        btnRow.spacing = 8
        btnRow.translatesAutoresizingMaskIntoConstraints = false

        skipBtn = NSButton(
            title: isZh ? "跳过此版本" : "Skip Version",
            target: self,
            action: #selector(skipVersion)
        )
        skipBtn.bezelStyle = .rounded

        let openGitHubBtn = NSButton(
            title: "GitHub",
            target: self,
            action: #selector(openReleasePage)
        )
        openGitHubBtn.bezelStyle = .rounded

        downloadBtn = NSButton(
            title: isZh ? "立即下载并更新" : "Download & Update",
            target: self,
            action: #selector(startUpdate)
        )
        downloadBtn.bezelStyle = .rounded
        downloadBtn.keyEquivalent = "\r"

        btnRow.addArrangedSubview(skipBtn)
        btnRow.addArrangedSubview(openGitHubBtn)
        btnRow.addArrangedSubview(NSView())
        btnRow.addArrangedSubview(downloadBtn)

        contentView.addSubview(heading)
        contentView.addSubview(scroll)
        contentView.addSubview(progressBar)
        contentView.addSubview(statusLabel)
        contentView.addSubview(btnRow)

        NSLayoutConstraint.activate([
            heading.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 16),
            heading.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            heading.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),

            scroll.topAnchor.constraint(equalTo: heading.bottomAnchor, constant: 10),
            scroll.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            scroll.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            scroll.bottomAnchor.constraint(equalTo: progressBar.topAnchor, constant: -10),

            progressBar.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            progressBar.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            progressBar.bottomAnchor.constraint(equalTo: statusLabel.topAnchor, constant: -6),

            statusLabel.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            statusLabel.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            statusLabel.bottomAnchor.constraint(equalTo: btnRow.topAnchor, constant: -12),

            btnRow.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            btnRow.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            btnRow.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -14),
        ])
    }

    @objc private func skipVersion() {
        UpdateManager.shared.skippedTag = release.tag
        close()
    }

    @objc private func openReleasePage() {
        NSWorkspace.shared.open(release.htmlURL)
    }

    @objc private func startUpdate() {
        downloadBtn.isEnabled = false
        skipBtn.isEnabled = false
        progressBar.isHidden = false
        progressBar.doubleValue = 0

        UpdateManager.shared.downloadAndInstall(
            release: release,
            onStatus: { [weak self] msg in
                self?.statusLabel.stringValue = msg
            },
            onProgress: { [weak self] ratio, written, total in
                guard let self else { return }
                self.progressBar.doubleValue = ratio
                if total > 0 {
                    let mbW = Double(written) / (1024 * 1024)
                    let mbT = Double(total) / (1024 * 1024)
                    let pct = Int((ratio * 100).rounded())
                    self.statusLabel.stringValue = self.isZh
                        ? String(format: "正在下载… %d%% (%.1f / %.1f MB)", pct, mbW, mbT)
                        : String(format: "Downloading… %d%% (%.1f / %.1f MB)", pct, mbW, mbT)
                }
            },
            onError: { [weak self] err in
                guard let self else { return }
                self.downloadBtn.isEnabled = true
                self.skipBtn.isEnabled = true
                self.statusLabel.stringValue = (self.isZh ? "更新失败：" : "Update failed: ") + err
            }
        )
    }
}
