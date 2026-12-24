import Foundation

/// AppLook macOS 原生界面 14 国语言本地化（自动跟随系统首选语言，并同步透传给 Rust 预览核心）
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

        // 欢迎页
        let welcomeReady: String
        let welcomeIntro: String
        let welcomeBulletAssoc: String
        let welcomeBulletExt: String
        let welcomeFeaturesTitle: String
        let welcomeAndroid: String
        let welcomeApple: String
        let welcomeOther: String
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
                windowTitle: "AppLook · 跨平台应用包快速预览与深度分析",
                menuFile: "文件",
                menuOpen: "打开应用包…",
                menuFileAssoc: "系统文件关联设置…",
                menuQuit: "退出 AppLook",
                btnOpen: "打开应用包…",
                btnFileAssoc: "文件关联设置…",
                btnQLExt: "Quick Look 扩展设置",
                statusIdle: "支持双击关联打开或拖拽 .apk / .aab / .ipa / .hap / .msix 预览",
                openPanelMessage: "选择需要预览与分析的应用安装包",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失败：",
                parseErrorTitle: "无法解析该应用包",
                pathLabel: "路径：",
                welcomeReady: "AppLook 已就绪",
                welcomeIntro: "支持 <strong>空格 Quick Look 预览</strong>（在 <strong>RustyFiles</strong> 与 <strong>Finder</strong> 中通用）以及 <strong>双击关联打开</strong> 独立窗口查看。",
                welcomeBulletAssoc: "点击上方 <strong>「文件关联设置…」</strong> 可按需勾选默认用 AppLook 双击打开的应用包格式（自动备份原关联、随时恢复）。",
                welcomeBulletExt: "点击 <strong>「Quick Look 扩展设置」</strong> 可确认 <code>AppLook Preview</code> 与 <code>AppLook Thumbnail</code> 已启用。",
                welcomeFeaturesTitle: "深度分析能力（内置离线 LibChecker-Rules 3,000+ 规则）",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>：顶部架构 Tab 切换查看原生库 <code>.so</code> 与 ELF 16KB 页对齐、离线点击查库详情、四大组件与 <code>exported</code> 标注、MultiDex、AGP 版本与签名证书。",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>：Mach-O 真实架构 / FairPlay 砸壳检测 / PIE 保护、内嵌 Frameworks 点击查详情、iOS 17+ <code>PrivacyInfo.xcprivacy</code>、CgBI 图标解码与描述文件。",
                welcomeOther: "<strong>HarmonyOS &amp; Windows (.hap / .msix / .appx / .nupkg)</strong>：原生库 ELF 分析、包元信息、权限、能力、架构与高清图标提取。",
                welcomeDropTitle: "即时预览",
                welcomeDropDesc: "把任意应用包直接拖进本窗口，或双击已关联的安装包文件，即可立即查看完整体检报告。",
                assocWindowTitle: "系统文件关联设置 · AppLook",
                assocSummary: "勾选需要双击用 AppLook 打开的应用包格式（不影响空格 Quick Look 预览）",
                assocBtnMobile: "仅选移动包 (APK/AAB/IPA/HAP)",
                assocBtnAll: "全选",
                assocBtnNone: "取消全选",
                assocBtnRefresh: "刷新状态",
                assocBtnApply: "应用所选关联",
                assocNotLinked: "未关联",
                assocCurrentPrefix: "当前：",
                assocAppliedOK: "✓ 已成功更新系统文件关联！",
                assocPartialErrPrefix: "部分格式设置失败：",
                groupWindowsPkg: "Windows / 包"
            )
        case .zhHant:
            return Strings(
                windowTitle: "AppLook · 跨平台應用安裝包快速預覽與深度分析",
                menuFile: "檔案",
                menuOpen: "開啟應用包…",
                menuFileAssoc: "系統檔案關聯設定…",
                menuQuit: "結束 AppLook",
                btnOpen: "開啟應用包…",
                btnFileAssoc: "檔案關聯設定…",
                btnQLExt: "Quick Look 擴充設定",
                statusIdle: "支援雙擊開啟或拖曳 .apk / .aab / .ipa / .hap / .msix 預覽",
                openPanelMessage: "選擇要預覽與分析的應用安裝包",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失敗：",
                parseErrorTitle: "無法解析此應用包",
                pathLabel: "路徑：",
                welcomeReady: "AppLook 已就緒",
                welcomeIntro: "支援 <strong>空白鍵 Quick Look 預覽</strong>（適用於 <strong>RustyFiles</strong> 與 <strong>Finder</strong>）以及 <strong>雙擊關聯開啟</strong> 獨立視窗檢視。",
                welcomeBulletAssoc: "點擊上方 <strong>「檔案關聯設定…」</strong> 可勾選預設以 AppLook 雙擊開啟的格式（自動備份原關聯、隨時還原）。",
                welcomeBulletExt: "點擊 <strong>「Quick Look 擴充設定」</strong> 可確認 <code>AppLook Preview</code> 與 <code>AppLook Thumbnail</code> 已啟用。",
                welcomeFeaturesTitle: "深度分析能力（內建離線 LibChecker-Rules 3,000+ 規則）",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>：架構分頁切換原生函式庫 <code>.so</code> 與 ELF 16KB 頁對齊、離線點擊檢視函式庫詳情、四大元件、MultiDex 與簽章憑證。",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>：Mach-O 架構 / FairPlay 解密檢測 / PIE、內嵌 Frameworks 詳情、<code>PrivacyInfo.xcprivacy</code>、CgBI 圖示解碼與描述檔。",
                welcomeOther: "<strong>HarmonyOS &amp; Windows (.hap / .msix / .appx / .nupkg)</strong>：原生函式庫、中繼資料、權限、架構與高畫質圖示擷取。",
                welcomeDropTitle: "即時預覽",
                welcomeDropDesc: "將任意應用安裝包拖入此視窗，或雙擊已關聯的檔案，即可立即檢視完整分析報告。",
                assocWindowTitle: "系統檔案關聯設定 · AppLook",
                assocSummary: "勾選要雙擊以 AppLook 開啟的應用包格式（不影響空白鍵 Quick Look 預覽）",
                assocBtnMobile: "僅選行動包 (APK/AAB/IPA/HAP)",
                assocBtnAll: "全選",
                assocBtnNone: "取消全選",
                assocBtnRefresh: "重新整理",
                assocBtnApply: "套用關聯設定",
                assocNotLinked: "未關聯",
                assocCurrentPrefix: "目前：",
                assocAppliedOK: "✓ 已成功更新系統檔案關聯！",
                assocPartialErrPrefix: "部分格式設定失敗：",
                groupWindowsPkg: "Windows / 套件"
            )
        case .ja:
            return Strings(
                windowTitle: "AppLook · クロスプラットフォーム アプリパッケージ解析",
                menuFile: "ファイル",
                menuOpen: "パッケージを開く…",
                menuFileAssoc: "ファイル関連付け設定…",
                menuQuit: "AppLook を終了",
                btnOpen: "開く…",
                btnFileAssoc: "ファイル関連付け…",
                btnQLExt: "Quick Look 拡張設定",
                statusIdle: ".apk / .aab / .ipa / .hap / .msix をドロップまたはダブルクリックでプレビュー",
                openPanelMessage: "解析するアプリパッケージを選択してください",
                parsingPrefix: "解析中: ",
                parseFailedPrefix: "解析失敗: ",
                parseErrorTitle: "パッケージを解析できませんでした",
                pathLabel: "パス: ",
                welcomeReady: "AppLook の準備ができました",
                welcomeIntro: "<strong>RustyFiles</strong> や <strong>Finder</strong> での <strong>Space キー Quick Look プレビュー</strong> と <strong>ダブルクリック起動</strong> の両方に対応しています。",
                welcomeBulletAssoc: "上の <strong>「ファイル関連付け…」</strong> からダブルクリックで開く拡張子を選択できます（元の設定を自動バックアップ）。",
                welcomeBulletExt: "<strong>「Quick Look 拡張設定」</strong> で <code>AppLook Preview</code> と <code>AppLook Thumbnail</code> が有効か確認できます。",
                welcomeFeaturesTitle: "ディープ解析機能（オフライン LibChecker-Rules 3,000+ ルール内蔵）",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>: ABI タブ切替でネイティブ <code>.so</code>・16KB 整列チェック・オフライン SDK 詳細ポップアップ・コンポーネント・証明書を解析。",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>: Mach-O 構成・FairPlay 暗号化判定・PIE・Frameworks 詳細・<code>PrivacyInfo.xcprivacy</code>・CgBI デコード。",
                welcomeOther: "<strong>HarmonyOS &amp; Windows (.hap / .msix / .appx / .nupkg)</strong>: ネイティブライブラリ、権限、アーキテクチャ、高解像度アイコン抽出。",
                welcomeDropTitle: "今すぐプレビュー",
                welcomeDropDesc: "パッケージをこのウィンドウにドラッグ＆ドロップするか、関連付け済みファイルをダブルクリックしてください。",
                assocWindowTitle: "ファイル関連付け設定 · AppLook",
                assocSummary: "ダブルクリックで AppLook を起動する拡張子を選択（Quick Look には影響しません）",
                assocBtnMobile: "モバイルのみ (APK/AAB/IPA/HAP)",
                assocBtnAll: "すべて選択",
                assocBtnNone: "選択解除",
                assocBtnRefresh: "更新",
                assocBtnApply: "変更を適用",
                assocNotLinked: "未関連付け",
                assocCurrentPrefix: "現在: ",
                assocAppliedOK: "✓ ファイル関連付けを更新しました！",
                assocPartialErrPrefix: "一部で失敗: ",
                groupWindowsPkg: "Windows / パッケージ"
            )
        case .ko:
            return Strings(
                windowTitle: "AppLook · 크로스 플랫폼 앱 패키지 미리보기 및 분석",
                menuFile: "파일",
                menuOpen: "패키지 열기…",
                menuFileAssoc: "파일 연결 설정…",
                menuQuit: "AppLook 종료",
                btnOpen: "열기…",
                btnFileAssoc: "파일 연결…",
                btnQLExt: "Quick Look 확장 설정",
                statusIdle: ".apk / .aab / .ipa / .hap / .msix 파일을 끌어다 놓거나 더블클릭하여 미리보기",
                openPanelMessage: "미리보기 및 분석할 앱 패키지를 선택하세요",
                parsingPrefix: "분석 중: ",
                parseFailedPrefix: "분석 실패: ",
                parseErrorTitle: "앱 패키지를 분석할 수 없습니다",
                pathLabel: "경로: ",
                welcomeReady: "AppLook 준비 완료",
                welcomeIntro: "<strong>RustyFiles</strong>와 <strong>Finder</strong>에서 <strong>스페이스바 Quick Look 미리보기</strong> 및 <strong>더블클릭 열기</strong>를 지원합니다.",
                welcomeBulletAssoc: "상단의 <strong>「파일 연결…」</strong>에서 더블클릭 시 AppLook으로 열 형식을 선택할 수 있습니다 (기존 연결 자동 백업).",
                welcomeBulletExt: "<strong>「Quick Look 확장 설정」</strong>에서 <code>AppLook Preview</code> 및 <code>AppLook Thumbnail</code> 활성화를 확인하세요.",
                welcomeFeaturesTitle: "심층 분석 기능 (오프라인 LibChecker-Rules 3,000+ 규칙 내장)",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>: ABI 탭 전환 네이티브 <code>.so</code> 및 16KB 정렬 검사, 오프라인 SDK 상세 팝업, 4대 컴포넌트, 서명 인증서.",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>: Mach-O 아키텍처 / FairPlay 복호화 / PIE, 내장 Frameworks 상세, <code>PrivacyInfo.xcprivacy</code>, CgBI 아이콘 디코딩.",
                welcomeOther: "<strong>HarmonyOS &amp; Windows (.hap / .msix / .appx / .nupkg)</strong>: 네이티브 라이브러리, 메타데이터, 권한, 아키텍처 및 고해상도 아이콘 추출.",
                welcomeDropTitle: "즉시 미리보기",
                welcomeDropDesc: "앱 패키지를 이 창으로 드래그하거나 연결된 파일을 더블클릭하여 전체 분석 리포트를 확인하세요.",
                assocWindowTitle: "파일 연결 설정 · AppLook",
                assocSummary: "더블클릭 시 AppLook으로 열 패키지 형식을 선택하세요 (Quick Look에는 영향 없음)",
                assocBtnMobile: "모바일 패키지 (APK/AAB/IPA/HAP)",
                assocBtnAll: "전체 선택",
                assocBtnNone: "선택 해제",
                assocBtnRefresh: "새로고침",
                assocBtnApply: "변경 사항 적용",
                assocNotLinked: "연결 안 됨",
                assocCurrentPrefix: "현재: ",
                assocAppliedOK: "✓ 파일 연결이 업데이트되었습니다!",
                assocPartialErrPrefix: "일부 실패: ",
                groupWindowsPkg: "Windows / 패키지"
            )
        default:
            // English 以及欧洲/中东/东南亚语种采用国际通用英文宿主 UI（预览内容已完整本地化为对应 14 国语言）
            return Strings(
                windowTitle: "AppLook · Cross-platform App Package Inspector",
                menuFile: "File",
                menuOpen: "Open Package…",
                menuFileAssoc: "File Associations…",
                menuQuit: "Quit AppLook",
                btnOpen: "Open Package…",
                btnFileAssoc: "File Associations…",
                btnQLExt: "Quick Look Extensions",
                statusIdle: "Drop or double-click .apk / .aab / .ipa / .hap / .msix packages to inspect",
                openPanelMessage: "Select an application package to inspect",
                parsingPrefix: "Inspecting: ",
                parseFailedPrefix: "Failed to parse: ",
                parseErrorTitle: "Unable to parse this package",
                pathLabel: "Path: ",
                welcomeReady: "AppLook is Ready",
                welcomeIntro: "Supports <strong>Spacebar Quick Look previews</strong> in <strong>RustyFiles</strong> and <strong>Finder</strong>, plus <strong>double-click inspection</strong> in this window.",
                welcomeBulletAssoc: "Click <strong>File Associations…</strong> above to choose which formats open with AppLook on double-click (previous defaults are backed up automatically).",
                welcomeBulletExt: "Click <strong>Quick Look Extensions</strong> to confirm both <code>AppLook Preview</code> and <code>AppLook Thumbnail</code> are enabled.",
                welcomeFeaturesTitle: "Deep Inspection (Bundled Offline LibChecker-Rules 3,000+ Rules)",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>: ABI-tabbed native <code>.so</code> &amp; ELF 16KB alignment checks, clickable offline SDK encyclopedia, components &amp; <code>exported</code> flags, MultiDex, AGP version, and signing certs.",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>: Mach-O architectures, FairPlay encryption &amp; PIE checks, clickable Frameworks details, iOS 17+ <code>PrivacyInfo.xcprivacy</code>, CgBI PNG decoding, and provisioning profiles.",
                welcomeOther: "<strong>HarmonyOS &amp; Windows (.hap / .msix / .appx / .nupkg)</strong>: Native ELF libs, metadata, permissions, capabilities, architectures, and high-res icons.",
                welcomeDropTitle: "Instant Preview",
                welcomeDropDesc: "Drag and drop any package file into this window, or double-click an associated package, to inspect it immediately.",
                assocWindowTitle: "File Associations · AppLook",
                assocSummary: "Select formats to open with AppLook on double-click (does not affect Spacebar Quick Look)",
                assocBtnMobile: "Mobile Only (APK/AAB/IPA/HAP)",
                assocBtnAll: "Select All",
                assocBtnNone: "Clear All",
                assocBtnRefresh: "Refresh",
                assocBtnApply: "Apply Changes",
                assocNotLinked: "Not associated",
                assocCurrentPrefix: "Current: ",
                assocAppliedOK: "✓ System file associations updated!",
                assocPartialErrPrefix: "Some formats failed: ",
                groupWindowsPkg: "Windows / Packages"
            )
        }
    }
}
