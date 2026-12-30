import Foundation

/// AppLook macOS 原生界面本地化（自动跟随系统首选语言，并同步透传给 Rust 预览核心）
enum L10n {
    enum Lang: String {
        case en, zhHans, zhHant, ja, ko, de, es, fr, pt, ru, ar, it, tr, vi
    }

    /// 获取当前 macOS 系统首选语言 BCP-47 标识（用于透传给 Rust `applook_render_html_with_lang`）
    static func preferredLocaleTag() -> String {
        Locale.preferredLanguages.first ?? Locale.current.identifier
    }

    /// 归一化为 14 种内置界面语言之一
    static var current: Lang {
        let raw = preferredLocaleTag().replacingOccurrences(of: "_", with: "-").lowercased()
        if raw.hasPrefix("zh") {
            if raw.contains("hant") || raw.contains("-tw") || raw.contains("-hk") || raw.contains("-mo") {
                return .zhHant
            }
            return .zhHans
        }
        if raw.hasPrefix("ja") { return .ja }
        if raw.hasPrefix("ko") { return .ko }
        if raw.hasPrefix("de") { return .de }
        if raw.hasPrefix("es") { return .es }
        if raw.hasPrefix("fr") { return .fr }
        if raw.hasPrefix("pt") { return .pt }
        if raw.hasPrefix("ru") { return .ru }
        if raw.hasPrefix("ar") { return .ar }
        if raw.hasPrefix("it") { return .it }
        if raw.hasPrefix("tr") { return .tr }
        if raw.hasPrefix("vi") { return .vi }
        return .en
    }

    struct Strings {
        let windowTitle: String
        let menuAbout: String
        let menuGitHub: String
        let menuFile: String
        let menuOpen: String
        let menuFileAssoc: String
        let menuImportProdKeys: String
        let menuCheckUpdates: String
        let menuCompare: String
        let menuBatchRename: String
        let menuExportIcon: String
        let menuExportMd: String
        let menuExportJson: String
        let menuQuit: String

        let btnOpen: String
        let btnDiff: String
        let btnExport: String
        let btnRename: String
        let btnUndo: String
        let btnAdbInstall: String
        let btnFileAssoc: String
        let btnQLExt: String
        let btnUpdates: String
        let btnAbout: String
        let aboutSubtitle: String
        let aboutOpenGitHub: String
        let aboutClose: String
        let renameMenuSingle: String
        let renameMenuBatch: String
        let renameMenuRevertLog: String

        let statusIdle: String
        let openPanelMessage: String
        let parsingPrefix: String
        let parseFailedPrefix: String
        let parseErrorTitle: String
        let pathLabel: String

        // 空状态拖放提示
        let welcomeDropTitle: String
        let welcomeDropDesc: String

        // 文件关联弹窗
        let assocWindowTitle: String
        let assocSummary: String
        let assocBtnMobile: String
        let assocBtnAll: String
        let assocBtnNone: String
        let assocBtnRefresh: String
        let assocBtnApply: String
        let assocNotLinked: String
        let assocCurrentPrefix: String
        let assocAppliedOK: String
        let assocPartialErrPrefix: String
        let groupWindowsPkg: String

        // 批量重命名窗口
        let batchWindowTitle: String
        let batchChooseFolder: String
        let batchRecursive: String
        let batchScan: String
        let batchPatternLabel: String
        let batchPatternDefault: String
        let batchSelectAll: String
        let batchSelectNone: String
        let batchApply: String
        let batchRevertLog: String
        let batchColEnable: String
        let batchColStatus: String
        let batchColOriginal: String
        let batchColTarget: String
    }

    static var s: Strings {
        switch current {
        case .zhHans:
            return Strings(
                windowTitle: "AppLook",
                menuAbout: "关于 AppLook",
                menuGitHub: "访问 GitHub 仓库…",
                menuFile: "文件",
                menuOpen: "打开应用包或游戏目录…",
                menuFileAssoc: "文件关联设置…",
                menuImportProdKeys: "导入 Switch prod.keys…",
                menuCheckUpdates: "检查更新…",
                menuCompare: "对比两个文件…",
                menuBatchRename: "批量重命名…",
                menuExportIcon: "导出 PNG 图标…",
                menuExportMd: "导出 Markdown 报告…",
                menuExportJson: "导出 JSON 数据…",
                menuQuit: "退出 AppLook",
                btnOpen: "打开…",
                btnDiff: "对比…",
                btnExport: "导出 ▾",
                btnRename: "重命名 ▾",
                btnUndo: "撤销",
                btnAdbInstall: "ADB 安装",
                btnFileAssoc: "文件关联…",
                btnQLExt: "Quick Look 扩展",
                btnUpdates: "检查更新",
                btnAbout: "关于",
                aboutSubtitle: "应用安装包与主机游戏包快速预览工具",
                aboutOpenGitHub: "访问 GitHub",
                aboutClose: "关闭",
                renameMenuSingle: "重命名当前文件…",
                renameMenuBatch: "批量重命名文件夹…",
                renameMenuRevertLog: "从日志撤销重命名…",
                statusIdle: "",
                openPanelMessage: "选择应用安装包、游戏镜像或游戏目录",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失败：",
                parseErrorTitle: "无法解析该文件",
                pathLabel: "路径：",
                welcomeDropTitle: "拖入应用包或游戏文件",
                welcomeDropDesc: "拖入 1 个文件或目录查看，拖入 2 个文件对比",
                assocWindowTitle: "文件关联设置",
                assocSummary: "勾选双击用 AppLook 打开的格式（不影响空格 Quick Look 预览）",
                assocBtnMobile: "仅选移动包 (APK/AAB/IPA/HAP)",
                assocBtnAll: "全选",
                assocBtnNone: "取消全选",
                assocBtnRefresh: "刷新",
                assocBtnApply: "应用",
                assocNotLinked: "未关联",
                assocCurrentPrefix: "当前：",
                assocAppliedOK: "已更新文件关联。",
                assocPartialErrPrefix: "部分格式设置失败：",
                groupWindowsPkg: "Windows / 包",
                batchWindowTitle: "批量重命名 · AppLook",
                batchChooseFolder: "选择文件夹…",
                batchRecursive: "包含子目录",
                batchScan: "重新扫描",
                batchPatternLabel: "命名模板：",
                batchPatternDefault: "默认格式（自动）",
                batchSelectAll: "全选需改项",
                batchSelectNone: "取消全选",
                batchApply: "执行批量重命名",
                batchRevertLog: "从日志撤销…",
                batchColEnable: "改名",
                batchColStatus: "状态",
                batchColOriginal: "原文件名",
                batchColTarget: "新文件名"
            )
        case .zhHant:
            return Strings(
                windowTitle: "AppLook",
                menuAbout: "關於 AppLook",
                menuGitHub: "開啟 GitHub 儲存庫…",
                menuFile: "檔案",
                menuOpen: "開啟應用包或遊戲目錄…",
                menuFileAssoc: "檔案關聯設定…",
                menuImportProdKeys: "匯入 Switch prod.keys…",
                menuCheckUpdates: "檢查更新…",
                menuCompare: "比對兩個檔案…",
                menuBatchRename: "批次重新命名…",
                menuExportIcon: "匯出 PNG 圖示…",
                menuExportMd: "匯出 Markdown 報告…",
                menuExportJson: "匯出 JSON 資料…",
                menuQuit: "結束 AppLook",
                btnOpen: "開啟…",
                btnDiff: "比對…",
                btnExport: "匯出 ▾",
                btnRename: "重新命名 ▾",
                btnUndo: "復原",
                btnAdbInstall: "ADB 安裝",
                btnFileAssoc: "檔案關聯…",
                btnQLExt: "Quick Look 擴充",
                btnUpdates: "檢查更新",
                btnAbout: "關於",
                aboutSubtitle: "應用安裝包與主機遊戲包快速預覽工具",
                aboutOpenGitHub: "前往 GitHub",
                aboutClose: "關閉",
                renameMenuSingle: "重新命名目前檔案…",
                renameMenuBatch: "批次重新命名資料夾…",
                renameMenuRevertLog: "從紀錄還原重新命名…",
                statusIdle: "",
                openPanelMessage: "選擇應用安裝包、遊戲映像或遊戲目錄",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失敗：",
                parseErrorTitle: "無法解析此檔案",
                pathLabel: "路徑：",
                welcomeDropTitle: "拖入應用包或遊戲檔案",
                welcomeDropDesc: "拖入 1 個檔案或目錄檢視，拖入 2 個檔案對比",
                assocWindowTitle: "檔案關聯設定",
                assocSummary: "勾選雙擊以 AppLook 開啟的格式（不影響空白鍵 Quick Look 預覽）",
                assocBtnMobile: "僅選行動包 (APK/AAB/IPA/HAP)",
                assocBtnAll: "全選",
                assocBtnNone: "取消全選",
                assocBtnRefresh: "重新整理",
                assocBtnApply: "套用",
                assocNotLinked: "未關聯",
                assocCurrentPrefix: "目前：",
                assocAppliedOK: "已更新檔案關聯。",
                assocPartialErrPrefix: "部分格式設定失敗：",
                groupWindowsPkg: "Windows / 套件",
                batchWindowTitle: "批次重新命名 · AppLook",
                batchChooseFolder: "選擇資料夾…",
                batchRecursive: "包含子目錄",
                batchScan: "重新掃描",
                batchPatternLabel: "命名範本：",
                batchPatternDefault: "預設格式（自動）",
                batchSelectAll: "全選變更項",
                batchSelectNone: "取消全選",
                batchApply: "執行批次重新命名",
                batchRevertLog: "從紀錄還原…",
                batchColEnable: "套用",
                batchColStatus: "狀態",
                batchColOriginal: "原檔案名稱",
                batchColTarget: "新檔案名稱"
            )
        case .ja:
            return Strings(
                windowTitle: "AppLook",
                menuAbout: "AppLook について",
                menuGitHub: "GitHub リポジトリを開く…",
                menuFile: "ファイル",
                menuOpen: "パッケージまたはゲームフォルダを開く…",
                menuFileAssoc: "ファイル関連付け…",
                menuImportProdKeys: "Switch prod.keys をインポート…",
                menuCheckUpdates: "アップデートを確認…",
                menuCompare: "2つのパッケージを比較…",
                menuBatchRename: "フォルダを一括リネーム…",
                menuExportIcon: "PNG アイコンを書き出し…",
                menuExportMd: "Markdown レポートを書き出し…",
                menuExportJson: "JSON データを書き出し…",
                menuQuit: "AppLook を終了",
                btnOpen: "開く…",
                btnDiff: "比較…",
                btnExport: "書き出し ▾",
                btnRename: "リネーム ▾",
                btnUndo: "元に戻す",
                btnAdbInstall: "ADB インストール",
                btnFileAssoc: "関連付け…",
                btnQLExt: "Quick Look 拡張",
                btnUpdates: "アップデート",
                btnAbout: "概要",
                aboutSubtitle: "アプリ・ゲームパッケージ向けクイックプレビューツール",
                aboutOpenGitHub: "GitHub を開く",
                aboutClose: "閉じる",
                renameMenuSingle: "現在のファイルをリネーム…",
                renameMenuBatch: "フォルダを一括リネーム…",
                renameMenuRevertLog: "ログからリネームを復元…",
                statusIdle: "",
                openPanelMessage: "解析するパッケージまたはゲームフォルダを選択してください",
                parsingPrefix: "解析中: ",
                parseFailedPrefix: "解析失敗: ",
                parseErrorTitle: "パッケージを解析できませんでした",
                pathLabel: "パス: ",
                welcomeDropTitle: "パッケージファイルをドロップ",
                welcomeDropDesc: "1 件ドロップで表示、2 件ドロップで比較",
                assocWindowTitle: "ファイル関連付け",
                assocSummary: "ダブルクリックで AppLook を起動する拡張子を選択（Quick Look には影響しません）",
                assocBtnMobile: "モバイルのみ (APK/AAB/IPA/HAP)",
                assocBtnAll: "すべて選択",
                assocBtnNone: "選択解除",
                assocBtnRefresh: "更新",
                assocBtnApply: "適用",
                assocNotLinked: "未関連付け",
                assocCurrentPrefix: "現在: ",
                assocAppliedOK: "関連付けを更新しました。",
                assocPartialErrPrefix: "一部で失敗: ",
                groupWindowsPkg: "Windows / パッケージ",
                batchWindowTitle: "一括リネーム · AppLook",
                batchChooseFolder: "フォルダを選択…",
                batchRecursive: "サブフォルダを含む",
                batchScan: "再スキャン",
                batchPatternLabel: "テンプレート:",
                batchPatternDefault: "標準フォーマット（自動）",
                batchSelectAll: "変更対象を全選択",
                batchSelectNone: "選択解除",
                batchApply: "一括リネームを実行",
                batchRevertLog: "ログから復元…",
                batchColEnable: "対象",
                batchColStatus: "状態",
                batchColOriginal: "元のファイル名",
                batchColTarget: "新しいファイル名"
            )
        case .ko:
            return Strings(
                windowTitle: "AppLook",
                menuAbout: "AppLook 정보",
                menuGitHub: "GitHub 저장소 열기…",
                menuFile: "파일",
                menuOpen: "패키지 또는 게임 폴더 열기…",
                menuFileAssoc: "파일 연결…",
                menuImportProdKeys: "Switch prod.keys 가져오기…",
                menuCheckUpdates: "업데이트 확인…",
                menuCompare: "두 패키지 비교…",
                menuBatchRename: "폴더 일괄 이름 변경…",
                menuExportIcon: "PNG 아이콘 내보내기…",
                menuExportMd: "Markdown 리포트 내보내기…",
                menuExportJson: "JSON 데이터 내보내기…",
                menuQuit: "AppLook 종료",
                btnOpen: "열기…",
                btnDiff: "비교…",
                btnExport: "내보내기 ▾",
                btnRename: "이름 변경 ▾",
                btnUndo: "실행 취소",
                btnAdbInstall: "ADB 설치",
                btnFileAssoc: "파일 연결…",
                btnQLExt: "Quick Look 확장",
                btnUpdates: "업데이트",
                btnAbout: "정보",
                aboutSubtitle: "앱 및 게임 패키지 빠른 미리보기 도구",
                aboutOpenGitHub: "GitHub 열기",
                aboutClose: "닫기",
                renameMenuSingle: "현재 파일 이름 변경…",
                renameMenuBatch: "폴더 일괄 이름 변경…",
                renameMenuRevertLog: "로그에서 이름 복원…",
                statusIdle: "",
                openPanelMessage: "미리보기 및 분석할 패키지 또는 게임 폴더를 선택하세요",
                parsingPrefix: "분석 중: ",
                parseFailedPrefix: "분석 실패: ",
                parseErrorTitle: "앱 패키지를 분석할 수 없습니다",
                pathLabel: "경로: ",
                welcomeDropTitle: "패키지 파일을 끌어다 놓으세요",
                welcomeDropDesc: "1개 드롭 시 보기, 2개 드롭 시 비교",
                assocWindowTitle: "파일 연결 설정",
                assocSummary: "더블클릭 시 AppLook으로 열 형식을 선택하세요 (Quick Look에는 영향 없음)",
                assocBtnMobile: "모바일 패키지 (APK/AAB/IPA/HAP)",
                assocBtnAll: "전체 선택",
                assocBtnNone: "선택 해제",
                assocBtnRefresh: "새로고침",
                assocBtnApply: "적용",
                assocNotLinked: "연결 안 됨",
                assocCurrentPrefix: "현재: ",
                assocAppliedOK: "파일 연결이 업데이트되었습니다.",
                assocPartialErrPrefix: "일부 실패: ",
                groupWindowsPkg: "Windows / 패키지",
                batchWindowTitle: "일괄 이름 변경 · AppLook",
                batchChooseFolder: "폴더 선택…",
                batchRecursive: "하위 폴더 포함",
                batchScan: "다시 스캔",
                batchPatternLabel: "이름 템플릿:",
                batchPatternDefault: "기본 형식 (자동)",
                batchSelectAll: "변경 항목 모두 선택",
                batchSelectNone: "선택 해제",
                batchApply: "일괄 변경 적용",
                batchRevertLog: "로그에서 복원…",
                batchColEnable: "적용",
                batchColStatus: "상태",
                batchColOriginal: "원본 파일명",
                batchColTarget: "변경 후 파일명"
            )
        default:
            return Strings(
                windowTitle: "AppLook",
                menuAbout: "About AppLook",
                menuGitHub: "Open GitHub Repository…",
                menuFile: "File",
                menuOpen: "Open Package or Game Folder…",
                menuFileAssoc: "File Associations…",
                menuImportProdKeys: "Import Switch prod.keys…",
                menuCheckUpdates: "Check for Updates…",
                menuCompare: "Compare Two Packages…",
                menuBatchRename: "Batch Rename Folder…",
                menuExportIcon: "Export PNG Icon…",
                menuExportMd: "Export Markdown Report…",
                menuExportJson: "Export JSON…",
                menuQuit: "Quit AppLook",
                btnOpen: "Open…",
                btnDiff: "Diff…",
                btnExport: "Export ▾",
                btnRename: "Rename ▾",
                btnUndo: "Undo",
                btnAdbInstall: "ADB Install",
                btnFileAssoc: "Associations…",
                btnQLExt: "QL Extensions",
                btnUpdates: "Updates",
                btnAbout: "About",
                aboutSubtitle: "Instant preview & inspector for app and game packages",
                aboutOpenGitHub: "Open GitHub",
                aboutClose: "Close",
                renameMenuSingle: "Rename Current File…",
                renameMenuBatch: "Batch Rename Folder…",
                renameMenuRevertLog: "Revert from Rename Log…",
                statusIdle: "",
                openPanelMessage: "Select an application package, game image, or extracted game folder",
                parsingPrefix: "Inspecting: ",
                parseFailedPrefix: "Failed to parse: ",
                parseErrorTitle: "Unable to parse this package",
                pathLabel: "Path: ",
                welcomeDropTitle: "Drop Package Files Here",
                welcomeDropDesc: "Drop 1 file or game folder to inspect, or 2 files to compare",
                assocWindowTitle: "File Associations",
                assocSummary: "Select formats to open with AppLook on double-click (does not affect Spacebar Quick Look)",
                assocBtnMobile: "Mobile Only (APK/AAB/IPA/HAP)",
                assocBtnAll: "Select All",
                assocBtnNone: "Clear All",
                assocBtnRefresh: "Refresh",
                assocBtnApply: "Apply",
                assocNotLinked: "Not associated",
                assocCurrentPrefix: "Current: ",
                assocAppliedOK: "File associations updated.",
                assocPartialErrPrefix: "Some formats failed: ",
                groupWindowsPkg: "Windows / Packages",
                batchWindowTitle: "Batch Rename Folder · AppLook",
                batchChooseFolder: "Choose Folder…",
                batchRecursive: "Include Subfolders",
                batchScan: "Rescan",
                batchPatternLabel: "Pattern:",
                batchPatternDefault: "Default Format (Auto)",
                batchSelectAll: "Select Changed",
                batchSelectNone: "Clear All",
                batchApply: "Apply Batch Rename",
                batchRevertLog: "Revert from Log…",
                batchColEnable: "Use",
                batchColStatus: "Status",
                batchColOriginal: "Original Name",
                batchColTarget: "New Name"
            )
        }
    }
}
