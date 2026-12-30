import AppKit
import Foundation

/// 批量规范重命名文件夹工作台（支持预设与自定义模板、实时逐项预览勾选、自动写入回滚日志与一键撤销）
final class BatchRenameWindowController: NSWindowController, NSTableViewDataSource, NSTableViewDelegate {
    /// 表格单行视图模型（包含启用勾选状态与 Rust 返回的重命名计划项）
    private struct RowModel {
        var enabled: Bool
        var item: AppLookBridge.RenamePlanItemDTO
    }

    private let folderField = NSTextField()
    private let recursiveCheck = NSButton(checkboxWithTitle: L10n.s.batchRecursive, target: nil, action: nil)
    private let presetPopup = NSPopUpButton()
    private let patternField = NSTextField()
    private let tableView = NSTableView()
    private let summaryLabel = NSTextField(labelWithString: "")
    private let applyBtn = NSButton()
    private let scanBtn = NSButton()

    private var selectedDirURL: URL?
    private var rows: [RowModel] = []
    private var lastLogURL: URL?

    private let patternPresets: [(title: String, pattern: String)] = [
        (L10n.s.batchPatternDefault, ""),
        ("{title} [{tid}]", "{title} [{tid}]"),
        ("{title} [{tid}] [v{version}]", "{title} [{tid}] [v{version}]"),
        ("{title} [{tid}] [{region}] [v{version}]", "{title} [{tid}] [{region}] [v{version}]"),
        ("{orig} [{tid}]", "{orig} [{tid}]"),
        ("{cid}", "{cid}"),
        ("{title} - v{version} ({code})", "{title} - v{version} ({code})"),
    ]

    private var isZh: Bool {
        L10n.current == .zhHans || L10n.current == .zhHant
    }

    init(initialDirectory: URL? = nil) {
        let win = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 840, height: 560),
            styleMask: [.titled, .closable, .resizable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        win.title = L10n.s.batchWindowTitle
        win.minSize = NSSize(width: 680, height: 420)
        super.init(window: win)
        buildUI()
        if let dir = initialDirectory {
            selectedDirURL = dir
            folderField.stringValue = dir.path
            rescan()
        }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    /// 若尚未手动选定目录，自动同步当前预览文件所在目录并扫描
    func syncDirectoryIfEmpty(_ dir: URL) {
        if selectedDirURL == nil {
            selectedDirURL = dir
            folderField.stringValue = dir.path
            rescan()
        }
    }

    /// 构建目录选择、模板预设、预览表格与底部动作栏界面
    private func buildUI() {
        guard let contentView = window?.contentView else { return }
        let s = L10n.s

        // 1. 顶部目录选择行
        folderField.placeholderString = isZh ? "请选择包含应用包或游戏包的文件夹…" : "Select a folder containing packages or games..."
        folderField.isEditable = false
        folderField.lineBreakMode = .byTruncatingMiddle

        let chooseBtn = NSButton(title: s.batchChooseFolder, target: self, action: #selector(chooseFolder))
        chooseBtn.bezelStyle = .rounded

        recursiveCheck.state = .off
        recursiveCheck.target = self
        recursiveCheck.action = #selector(rescan)

        scanBtn.title = s.batchScan
        scanBtn.bezelStyle = .rounded
        scanBtn.target = self
        scanBtn.action = #selector(rescan)

        let dirRow = NSStackView(views: [folderField, chooseBtn, recursiveCheck, scanBtn])
        dirRow.orientation = .horizontal
        dirRow.spacing = 8
        dirRow.alignment = .centerY
        dirRow.translatesAutoresizingMaskIntoConstraints = false

        // 2. 模板预设与自定义输入行
        let patternLbl = NSTextField(labelWithString: s.batchPatternLabel)
        patternLbl.font = .systemFont(ofSize: 12.5, weight: .medium)

        for preset in patternPresets {
            presetPopup.addItem(withTitle: preset.title)
        }
        presetPopup.target = self
        presetPopup.action = #selector(onPresetChanged)

        patternField.placeholderString = "{title} [{tid}] [v{version}] ({region})"
        patternField.target = self
        patternField.action = #selector(rescan)

        let patternRow = NSStackView(views: [patternLbl, presetPopup, patternField])
        patternRow.orientation = .horizontal
        patternRow.spacing = 8
        patternRow.alignment = .centerY
        patternRow.translatesAutoresizingMaskIntoConstraints = false

        let hintLbl = NSTextField(
            labelWithString: isZh
                ? "可用占位符：{title} {tid} {cid} {version} {region} {type} {console} {pkg} {code} {orig}"
                : "Placeholders: {title} {tid} {cid} {version} {region} {type} {console} {pkg} {code} {orig}"
        )
        hintLbl.font = .systemFont(ofSize: 11)
        hintLbl.textColor = .secondaryLabelColor
        hintLbl.translatesAutoresizingMaskIntoConstraints = false

        // 3. 中部预览表格
        let colEnable = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("enable"))
        colEnable.title = s.batchColEnable
        colEnable.width = 46
        colEnable.minWidth = 42
        colEnable.maxWidth = 54

        let colStatus = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("status"))
        colStatus.title = s.batchColStatus
        colStatus.width = 86
        colStatus.minWidth = 68
        colStatus.maxWidth = 120

        let colOrig = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("orig"))
        colOrig.title = s.batchColOriginal
        colOrig.width = 310
        colOrig.minWidth = 160

        let colTarget = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("target"))
        colTarget.title = s.batchColTarget
        colTarget.width = 340
        colTarget.minWidth = 180

        tableView.addTableColumn(colEnable)
        tableView.addTableColumn(colStatus)
        tableView.addTableColumn(colOrig)
        tableView.addTableColumn(colTarget)
        tableView.usesAlternatingRowBackgroundColors = true
        tableView.rowHeight = 24
        tableView.dataSource = self
        tableView.delegate = self

        let scrollView = NSScrollView()
        scrollView.hasVerticalScroller = true
        scrollView.hasHorizontalScroller = true
        scrollView.borderType = .bezelBorder
        scrollView.documentView = tableView
        scrollView.translatesAutoresizingMaskIntoConstraints = false

        // 4. 底部操作栏
        let btnAll = NSButton(title: s.batchSelectAll, target: self, action: #selector(selectChangedRows))
        btnAll.bezelStyle = .rounded
        let btnNone = NSButton(title: s.batchSelectNone, target: self, action: #selector(clearSelections))
        btnNone.bezelStyle = .rounded

        summaryLabel.font = .systemFont(ofSize: 12)
        summaryLabel.textColor = .secondaryLabelColor
        summaryLabel.lineBreakMode = .byTruncatingMiddle
        summaryLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)

        let btnRevert = NSButton(title: s.batchRevertLog, target: self, action: #selector(revertFromLog))
        btnRevert.bezelStyle = .rounded

        applyBtn.title = s.batchApply
        applyBtn.bezelStyle = .rounded
        applyBtn.keyEquivalent = "\r"
        applyBtn.target = self
        applyBtn.action = #selector(applyBatchRename)
        applyBtn.isEnabled = false

        let footer = NSStackView(views: [btnAll, btnNone, summaryLabel, btnRevert, applyBtn])
        footer.orientation = .horizontal
        footer.spacing = 8
        footer.alignment = .centerY
        footer.translatesAutoresizingMaskIntoConstraints = false

        contentView.addSubview(dirRow)
        contentView.addSubview(patternRow)
        contentView.addSubview(hintLbl)
        contentView.addSubview(scrollView)
        contentView.addSubview(footer)

        NSLayoutConstraint.activate([
            dirRow.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 14),
            dirRow.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            dirRow.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),

            patternRow.topAnchor.constraint(equalTo: dirRow.bottomAnchor, constant: 10),
            patternRow.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            patternRow.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),

            hintLbl.topAnchor.constraint(equalTo: patternRow.bottomAnchor, constant: 5),
            hintLbl.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            hintLbl.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),

            scrollView.topAnchor.constraint(equalTo: hintLbl.bottomAnchor, constant: 10),
            scrollView.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            scrollView.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            scrollView.bottomAnchor.constraint(equalTo: footer.topAnchor, constant: -12),

            footer.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            footer.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            footer.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -14),
        ])

        updateSummary()
    }

    /// 弹出文件夹选择面板并触发批量扫描
    @objc private func chooseFolder() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.allowsMultipleSelection = false
        panel.message = isZh ? "选择要批量重命名的文件夹" : "Choose a folder to batch rename packages"
        if panel.runModal() == .OK, let dir = panel.url {
            selectedDirURL = dir
            folderField.stringValue = dir.path
            rescan()
        }
    }

    /// 切换命名模板预设并刷新预览列表
    @objc private func onPresetChanged() {
        let idx = presetPopup.indexOfSelectedItem
        if idx >= 0 && idx < patternPresets.count {
            patternField.stringValue = patternPresets[idx].pattern
        }
        rescan()
    }

    /// 在后台线程扫描目录生成批量重命名计划并刷新表格
    @objc func rescan() {
        guard let dir = selectedDirURL else { return }
        let rec = (recursiveCheck.state == .on)
        let pat = patternField.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        scanBtn.isEnabled = false
        applyBtn.isEnabled = false
        summaryLabel.stringValue = isZh ? "正在扫描文件…" : "Scanning packages..."

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let resp = AppLookBridge.planBatchRename(
                dirURL: dir,
                recursive: rec,
                pattern: pat.isEmpty ? nil : pat
            )
            DispatchQueue.main.async {
                guard let self else { return }
                self.scanBtn.isEnabled = true
                guard let resp else {
                    self.rows = []
                    self.tableView.reloadData()
                    self.summaryLabel.stringValue = self.isZh ? "扫描失败" : "Scan failed"
                    return
                }
                if let err = resp.error, !err.isEmpty {
                    self.rows = []
                    self.tableView.reloadData()
                    self.summaryLabel.stringValue = err
                    return
                }
                self.rows = resp.items.map { RowModel(enabled: $0.changed, item: $0) }
                self.tableView.reloadData()
                self.updateSummary()
            }
        }
    }

    @objc private func selectChangedRows() {
        for i in rows.indices {
            rows[i].enabled = rows[i].item.changed
        }
        tableView.reloadData()
        updateSummary()
    }

    @objc private func clearSelections() {
        for i in rows.indices {
            rows[i].enabled = false
        }
        tableView.reloadData()
        updateSummary()
    }

    /// 返回应用专属的重命名历史存放目录（~/Library/Application Support/AppLook/rename-history）
    private static func historyDirectoryURL() -> URL? {
        guard let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else {
            return nil
        }
        let dir = appSupport.appendingPathComponent("AppLook/rename-history", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    /// 执行已勾选条目的批量重命名并自动将撤销记录保存至应用专属目录（标准 JSON，不写入目标文件夹）
    @objc private func applyBatchRename() {
        guard selectedDirURL != nil else { return }
        let selectedItems = rows.filter { $0.enabled && $0.item.changed }.map { $0.item }
        guard !selectedItems.isEmpty else { return }

        let histDir = Self.historyDirectoryURL()
        applyBtn.isEnabled = false
        summaryLabel.stringValue = isZh ? "正在执行批量重命名…" : "Applying batch rename..."

        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let resp = AppLookBridge.applyBatchRename(items: selectedItems, logDirURL: histDir)
            DispatchQueue.main.async {
                guard let self else { return }
                guard let resp else {
                    self.summaryLabel.stringValue = self.isZh ? "执行失败" : "Apply failed"
                    self.updateSummary()
                    return
                }
                if let err = resp.error, !err.isEmpty {
                    let alert = NSAlert()
                    alert.messageText = self.isZh ? "批量重命名失败" : "Batch Rename Failed"
                    alert.informativeText = err
                    alert.runModal()
                    self.rescan()
                    return
                }
                if let lp = resp.log_path {
                    self.lastLogURL = URL(fileURLWithPath: lp)
                }
                let alert = NSAlert()
                alert.messageText = self.isZh
                    ? "已完成 \(resp.applied) 个文件重命名"
                    : "Renamed \(resp.applied) file(s)"
                if let lp = resp.log_path {
                    alert.informativeText = self.isZh
                        ? "已保存撤销记录：\n\(lp)\n可随时通过「从日志撤销…」还原。"
                        : "Undo record saved to:\n\(lp)\nUse \"Revert from Log…\" anytime to undo."
                }
                alert.runModal()
                self.rescan()
            }
        }
    }

    /// 选择历史重命名记录文件（.json 或旧版 .log）还原原始文件名
    @objc func revertFromLog() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        if let histDir = Self.historyDirectoryURL() {
            panel.directoryURL = histDir
        } else if let dir = selectedDirURL {
            panel.directoryURL = dir
        }
        panel.message = isZh
            ? "选择重命名记录文件 (applook_rename_*.json) 以还原"
            : "Select a rename history file (applook_rename_*.json) to revert"
        guard panel.runModal() == .OK, let logURL = panel.url else { return }

        guard let resp = AppLookBridge.revertRenameLog(logURL: logURL, dryRun: false) else {
            return
        }
        let alert = NSAlert()
        if let err = resp.error, !err.isEmpty {
            alert.messageText = isZh ? "还原失败" : "Revert Failed"
            alert.informativeText = err
        } else {
            let restored = resp.items.filter { $0.changed }.count
            alert.messageText = isZh
                ? "已还原 \(restored) / \(resp.items.count) 个文件"
                : "Restored \(restored) of \(resp.items.count) file(s)"
            alert.informativeText = logURL.lastPathComponent
        }
        alert.runModal()
        if selectedDirURL != nil {
            rescan()
        }
    }

    /// 刷新底部扫描统计文案与执行按钮可用状态
    private func updateSummary() {
        let total = rows.count
        let changed = rows.filter { $0.item.changed }.count
        let checked = rows.filter { $0.enabled && $0.item.changed }.count
        applyBtn.isEnabled = checked > 0
        if total == 0 {
            summaryLabel.stringValue = selectedDirURL == nil
                ? (isZh ? "请选择文件夹开始扫描" : "Choose a folder to begin")
                : (isZh ? "未扫描到受支持的应用包或游戏包" : "No supported packages found")
        } else {
            summaryLabel.stringValue = isZh
                ? "共 \(total) 项 · 可改名 \(changed) 项 · 已选 \(checked) 项"
                : "\(total) scanned · \(changed) renameable · \(checked) selected"
        }
    }

    // MARK: - NSTableViewDataSource & Delegate

    func numberOfRows(in tableView: NSTableView) -> Int {
        rows.count
    }

    func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        guard row >= 0 && row < rows.count, let colId = tableColumn?.identifier.rawValue else { return nil }
        let entry = rows[row]

        if colId == "enable" {
            let cb = NSButton(checkboxWithTitle: "", target: self, action: #selector(onRowCheckboxToggled(_:)))
            cb.tag = row
            cb.isEnabled = entry.item.changed
            cb.state = entry.enabled ? .on : .off
            return cb
        }

        let cell = NSTextField(labelWithString: "")
        cell.lineBreakMode = .byTruncatingMiddle
        cell.font = .systemFont(ofSize: 12)

        switch colId {
        case "status":
            if let note = entry.item.note, !note.isEmpty {
                cell.stringValue = isZh ? "跳过" : "Skip"
                cell.textColor = .systemOrange
                cell.toolTip = note
            } else if entry.item.changed {
                cell.stringValue = isZh ? "待重命名" : "Rename"
                cell.textColor = .systemBlue
            } else {
                cell.stringValue = isZh ? "无需修改" : "OK"
                cell.textColor = .secondaryLabelColor
            }
        case "orig":
            cell.stringValue = URL(fileURLWithPath: entry.item.old_path).lastPathComponent
            cell.toolTip = entry.item.old_path
        case "target":
            cell.stringValue = URL(fileURLWithPath: entry.item.new_path).lastPathComponent
            cell.toolTip = entry.item.new_path
            if entry.item.changed {
                cell.font = .monospacedSystemFont(ofSize: 11.5, weight: .medium)
            } else {
                cell.textColor = .secondaryLabelColor
            }
        default:
            break
        }
        return cell
    }

    @objc private func onRowCheckboxToggled(_ sender: NSButton) {
        let idx = sender.tag
        guard idx >= 0 && idx < rows.count else { return }
        rows[idx].enabled = (sender.state == .on)
        updateSummary()
    }
}
