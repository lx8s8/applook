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
        let menuFile: String
        let menuOpen: String
        let menuFileAssoc: String
        let menuQuit: String
        let btnOpen: String
        let btnFileAssoc: String
        let btnQLExt: String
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
    }

    static var s: Strings {
        switch current {
        case .zhHans:
            return Strings(
                windowTitle: "AppLook",
                menuFile: "文件",
                menuOpen: "打开应用包…",
                menuFileAssoc: "文件关联设置…",
                menuQuit: "退出 AppLook",
                btnOpen: "打开…",
                btnFileAssoc: "文件关联…",
                btnQLExt: "Quick Look 扩展",
                statusIdle: "",
                openPanelMessage: "选择应用安装包",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失败：",
                parseErrorTitle: "无法解析该应用包",
                pathLabel: "路径：",
                welcomeDropTitle: "拖入应用包文件",
                welcomeDropDesc: "拖入 1 个文件查看，拖入 2 个文件对比",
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
                groupWindowsPkg: "Windows / 包"
            )
        case .zhHant:
            return Strings(
                windowTitle: "AppLook",
                menuFile: "檔案",
                menuOpen: "開啟應用包…",
                menuFileAssoc: "檔案關聯設定…",
                menuQuit: "結束 AppLook",
                btnOpen: "開啟…",
                btnFileAssoc: "檔案關聯…",
                btnQLExt: "Quick Look 擴充",
                statusIdle: "",
                openPanelMessage: "選擇應用安裝包",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失敗：",
                parseErrorTitle: "無法解析此應用包",
                pathLabel: "路徑：",
                welcomeDropTitle: "拖入應用包檔案",
                welcomeDropDesc: "拖入 1 個檔案檢視，拖入 2 個檔案對比",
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
                groupWindowsPkg: "Windows / 套件"
            )
        case .ja:
            return Strings(
                windowTitle: "AppLook",
                menuFile: "ファイル",
                menuOpen: "パッケージを開く…",
                menuFileAssoc: "ファイル関連付け…",
                menuQuit: "AppLook を終了",
                btnOpen: "開く…",
                btnFileAssoc: "関連付け…",
                btnQLExt: "Quick Look 拡張",
                statusIdle: "",
                openPanelMessage: "アプリパッケージを選択",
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
                groupWindowsPkg: "Windows / パッケージ"
            )
        case .ko:
            return Strings(
                windowTitle: "AppLook",
                menuFile: "파일",
                menuOpen: "패키지 열기…",
                menuFileAssoc: "파일 연결…",
                menuQuit: "AppLook 종료",
                btnOpen: "열기…",
                btnFileAssoc: "파일 연결…",
                btnQLExt: "Quick Look 확장",
                statusIdle: "",
                openPanelMessage: "앱 패키지를 선택하세요",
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
                groupWindowsPkg: "Windows / 패키지"
            )
        default:
            return Strings(
                windowTitle: "AppLook",
                menuFile: "File",
                menuOpen: "Open Package…",
                menuFileAssoc: "File Associations…",
                menuQuit: "Quit AppLook",
                btnOpen: "Open…",
                btnFileAssoc: "File Associations…",
                btnQLExt: "Quick Look Extensions",
                statusIdle: "",
                openPanelMessage: "Select an application package",
                parsingPrefix: "Inspecting: ",
                parseFailedPrefix: "Failed to parse: ",
                parseErrorTitle: "Unable to parse this package",
                pathLabel: "Path: ",
                welcomeDropTitle: "Drop Package Files Here",
                welcomeDropDesc: "Drop 1 file to inspect, or 2 files to compare",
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
                groupWindowsPkg: "Windows / Packages"
            )
        }
    }
}
