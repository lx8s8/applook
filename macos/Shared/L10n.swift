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
        let renameMenuSingle: String
        let renameMenuBatch: String
        let renameMenuRevertLog: String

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
                windowTitle: "AppLook · 跨平台应用包快速预览与深度分析",
                menuFile: "文件",
                menuOpen: "打开应用包或游戏目录…",
                menuFileAssoc: "系统文件关联设置…",
                menuImportProdKeys: "导入 Switch prod.keys…",
                menuCheckUpdates: "检查更新…",
                menuCompare: "对比两个应用包…",
                menuBatchRename: "批量重命名文件夹…",
                menuExportIcon: "导出 PNG 图标…",
                menuExportMd: "导出 Markdown 审计报告…",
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
                renameMenuSingle: "重命名当前文件…",
                renameMenuBatch: "批量重命名文件夹…",
                renameMenuRevertLog: "从回滚日志撤销重命名…",
                statusIdle: "支持拖入或打开 .apk / .aab / .ipa / .hap / .msix / .pkg / .ffpfsc / .nsp / .xci / 游戏 ISO 与目录",
                openPanelMessage: "选择应用安装包、游戏镜像或解包游戏目录",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失败：",
                parseErrorTitle: "无法解析该应用包",
                pathLabel: "路径：",
                welcomeReady: "AppLook 已就绪",
                welcomeIntro: "支持 <strong>空格 Quick Look 预览</strong>（在 <strong>RustyFiles</strong> 与 <strong>Finder</strong> 中通用）以及 <strong>双击关联打开</strong> 独立窗口查看。",
                welcomeBulletAssoc: "点击上方 <strong>「文件关联…」</strong> 可按需勾选默认用 AppLook 双击打开的应用包格式（自动备份原关联、随时恢复）。",
                welcomeBulletExt: "点击 <strong>「Quick Look 扩展」</strong> 可确认 <code>AppLook Preview</code> 与 <code>AppLook Thumbnail</code> 已启用。",
                welcomeFeaturesTitle: "深度分析能力（内置离线 LibChecker-Rules 3,000+ 规则）",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>：顶部架构 Tab 切换查看原生库 <code>.so</code> 与 ELF 16KB 页对齐、离线点击查库详情、四大组件与 <code>exported</code> 标注、MultiDex、AGP 版本与签名证书。",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>：Mach-O 真实架构 / FairPlay 砸壳检测 / PIE 保护、内嵌 Frameworks 点击查详情、iOS 17+ <code>PrivacyInfo.xcprivacy</code>、CgBI 图标解码与描述文件。",
                welcomeOther: "<strong>HarmonyOS、Windows &amp; 主机游戏 (.hap / .msix / .pkg / .ffpfsc / .nsp / .xci / .exfat / .xex / 游戏 ISO &amp; 目录)</strong>：支持 PS2/PS3/PS4/PS5 游戏包与光盘镜像（封面、奖杯、OFC/FPKG、文件树与批量规范重命名）、Switch NSP/XCI、Wii U NUS、Xbox 360 STFS/XEX/ISO 以及鸿蒙/Windows 安装包。",
                welcomeDropTitle: "即时预览",
                welcomeDropDesc: "把任意应用包、主机游戏镜像或解包游戏文件夹拖进本窗口，或双击已关联文件，即可立即查看完整报告。",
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
                groupWindowsPkg: "Windows / 包",
                batchWindowTitle: "批量规范重命名 · AppLook",
                batchChooseFolder: "选择文件夹…",
                batchRecursive: "包含子目录",
                batchScan: "重新扫描",
                batchPatternLabel: "命名模板：",
                batchPatternDefault: "默认规范格式（自动适配）",
                batchSelectAll: "全选需改项",
                batchSelectNone: "取消全选",
                batchApply: "执行批量重命名",
                batchRevertLog: "从日志撤销…",
                batchColEnable: "改名",
                batchColStatus: "状态",
                batchColOriginal: "原文件名",
                batchColTarget: "目标规范名"
            )
        case .zhHant:
            return Strings(
                windowTitle: "AppLook · 跨平台應用安裝包快速預覽與深度分析",
                menuFile: "檔案",
                menuOpen: "開啟應用包或遊戲目錄…",
                menuFileAssoc: "系統檔案關聯設定…",
                menuImportProdKeys: "匯入 Switch prod.keys…",
                menuCheckUpdates: "檢查更新…",
                menuCompare: "比對兩個應用包…",
                menuBatchRename: "批次重新命名資料夾…",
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
                renameMenuSingle: "重新命名目前檔案…",
                renameMenuBatch: "批次重新命名資料夾…",
                renameMenuRevertLog: "從紀錄檔還原重新命名…",
                statusIdle: "支援拖曳或開啟 .apk / .aab / .ipa / .hap / .msix / .pkg / .ffpfsc / .nsp / .xci / 遊戲 ISO 與目錄",
                openPanelMessage: "選擇要預覽與分析的應用安裝包或遊戲目錄",
                parsingPrefix: "正在解析：",
                parseFailedPrefix: "解析失敗：",
                parseErrorTitle: "無法解析此應用包",
                pathLabel: "路徑：",
                welcomeReady: "AppLook 已就緒",
                welcomeIntro: "支援 <strong>空白鍵 Quick Look 預覽</strong>（適用於 <strong>RustyFiles</strong> 與 <strong>Finder</strong>）以及 <strong>雙擊關聯開啟</strong> 獨立視窗檢視。",
                welcomeBulletAssoc: "點擊上方 <strong>「檔案關聯…」</strong> 可勾選預設以 AppLook 雙擊開啟的格式（自動備份原關聯、隨時還原）。",
                welcomeBulletExt: "點擊 <strong>「Quick Look 擴充」</strong> 可確認 <code>AppLook Preview</code> 與 <code>AppLook Thumbnail</code> 已啟用。",
                welcomeFeaturesTitle: "深度分析能力（內建離線 LibChecker-Rules 3,000+ 規則）",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>：架構分頁切換原生函式庫 <code>.so</code> 與 ELF 16KB 頁對齊、離線點擊檢視函式庫詳情、四大元件、MultiDex 與簽章憑證。",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>：Mach-O 架構 / FairPlay 解密檢測 / PIE、內嵌 Frameworks 詳情、<code>PrivacyInfo.xcprivacy</code>、CgBI 圖示解碼與描述檔。",
                welcomeOther: "<strong>HarmonyOS、Windows &amp; 主機遊戲 (.hap / .msix / .pkg / .ffpfsc / .nsp / .xci / .exfat / .xex / 遊戲 ISO 與目錄)</strong>：支援 PS2/PS3/PS4/PS5 遊戲包與光碟、Switch NSP/XCI、Wii U NUS、Xbox 360 STFS/XEX/ISO 與鴻蒙/Windows 安裝包。",
                welcomeDropTitle: "即時預覽",
                welcomeDropDesc: "將任意應用安裝包、遊戲映像或解包遊戲資料夾拖入此視窗，即可立即檢視完整分析報告。",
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
                groupWindowsPkg: "Windows / 套件",
                batchWindowTitle: "批次標準重新命名 · AppLook",
                batchChooseFolder: "選擇資料夾…",
                batchRecursive: "包含子目錄",
                batchScan: "重新掃描",
                batchPatternLabel: "命名範本：",
                batchPatternDefault: "預設標準格式（自動適配）",
                batchSelectAll: "全選變更項",
                batchSelectNone: "取消全選",
                batchApply: "執行批次重新命名",
                batchRevertLog: "從紀錄還原…",
                batchColEnable: "套用",
                batchColStatus: "狀態",
                batchColOriginal: "原檔案名稱",
                batchColTarget: "目標檔案名稱"
            )
        case .ja:
            return Strings(
                windowTitle: "AppLook · クロスプラットフォーム アプリパッケージ解析",
                menuFile: "ファイル",
                menuOpen: "パッケージまたはゲームフォルダを開く…",
                menuFileAssoc: "ファイル関連付け設定…",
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
                renameMenuSingle: "現在のファイルをリネーム…",
                renameMenuBatch: "フォルダを一括リネーム…",
                renameMenuRevertLog: "ログからリネームを復元…",
                statusIdle: ".apk / .aab / .ipa / .hap / .msix / .pkg / .ffpfsc / .nsp / .xci / ゲーム ISO・フォルダをドロップ",
                openPanelMessage: "解析するパッケージまたはゲームフォルダを選択してください",
                parsingPrefix: "解析中: ",
                parseFailedPrefix: "解析失敗: ",
                parseErrorTitle: "パッケージを解析できませんでした",
                pathLabel: "パス: ",
                welcomeReady: "AppLook の準備ができました",
                welcomeIntro: "<strong>RustyFiles</strong> や <strong>Finder</strong> での <strong>Space キー Quick Look プレビュー</strong> と <strong>ダブルクリック起動</strong> の両方に対応しています。",
                welcomeBulletAssoc: "上の <strong>「関連付け…」</strong> からダブルクリックで開く拡張子を選択できます（元の設定を自動バックアップ）。",
                welcomeBulletExt: "<strong>「Quick Look 拡張」</strong> で <code>AppLook Preview</code> と <code>AppLook Thumbnail</code> が有効か確認できます。",
                welcomeFeaturesTitle: "ディープ解析機能（オフライン LibChecker-Rules 3,000+ ルール内蔵）",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>: ABI タブ切替でネイティブ <code>.so</code>・16KB 整列チェック・オフライン SDK 詳細ポップアップ・コンポーネント・証明書を解析。",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>: Mach-O 構成・FairPlay 暗号化判定・PIE・Frameworks 詳細・<code>PrivacyInfo.xcprivacy</code>・CgBI デコード。",
                welcomeOther: "<strong>HarmonyOS・Windows・ゲーム (.hap / .msix / .pkg / .ffpfsc / .nsp / .xci / .exfat / .xex / ISO・フォルダ)</strong>: PS2/PS3/PS4/PS5、Switch、Wii U NUS、Xbox 360 のゲームパッケージおよび各種インストーラーに対応。",
                welcomeDropTitle: "今すぐプレビュー",
                welcomeDropDesc: "パッケージやゲームフォルダをこのウィンドウにドラッグ＆ドロップしてください。",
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
                windowTitle: "AppLook · 크로스 플랫폼 앱 패키지 미리보기 및 분석",
                menuFile: "파일",
                menuOpen: "패키지 또는 게임 폴더 열기…",
                menuFileAssoc: "파일 연결 설정…",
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
                renameMenuSingle: "현재 파일 이름 변경…",
                renameMenuBatch: "폴더 일괄 이름 변경…",
                renameMenuRevertLog: "로그에서 이름 복원…",
                statusIdle: ".apk / .aab / .ipa / .hap / .msix / .pkg / .ffpfsc / .nsp / .xci / 게임 ISO·폴더 드롭하여 미리보기",
                openPanelMessage: "미리보기 및 분석할 패키지 또는 게임 폴더를 선택하세요",
                parsingPrefix: "분석 중: ",
                parseFailedPrefix: "분석 실패: ",
                parseErrorTitle: "앱 패키지를 분석할 수 없습니다",
                pathLabel: "경로: ",
                welcomeReady: "AppLook 준비 완료",
                welcomeIntro: "<strong>RustyFiles</strong>와 <strong>Finder</strong>에서 <strong>스페이스바 Quick Look 미리보기</strong> 및 <strong>더블클릭 열기</strong>를 지원합니다.",
                welcomeBulletAssoc: "상단의 <strong>「파일 연결…」</strong>에서 더블클릭 시 AppLook으로 열 형식을 선택할 수 있습니다 (기존 연결 자동 백업).",
                welcomeBulletExt: "<strong>「Quick Look 확장」</strong>에서 <code>AppLook Preview</code> 및 <code>AppLook Thumbnail</code> 활성화를 확인하세요.",
                welcomeFeaturesTitle: "심층 분석 기능 (오프라인 LibChecker-Rules 3,000+ 규칙 내장)",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>: ABI 탭 전환 네이티브 <code>.so</code> 및 16KB 정렬 검사, 오프라인 SDK 상세 팝업, 4대 컴포넌트, 서명 인증서.",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>: Mach-O 아키텍처 / FairPlay 복호화 / PIE, 내장 Frameworks 상세, <code>PrivacyInfo.xcprivacy</code>, CgBI 아이콘 디코딩.",
                welcomeOther: "<strong>HarmonyOS·Windows·콘솔 게임 (.hap / .msix / .pkg / .ffpfsc / .nsp / .xci / .exfat / .xex / ISO·폴더)</strong>: PS2/PS3/PS4/PS5, Switch, Wii U NUS, Xbox 360 및 데스크톱 패키지 분석.",
                welcomeDropTitle: "즉시 미리보기",
                welcomeDropDesc: "앱 패키지나 게임 폴더를 이 창으로 드래그하여 전체 분석 리포트를 확인하세요.",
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
                groupWindowsPkg: "Windows / 패키지",
                batchWindowTitle: "일괄 이름 변경 · AppLook",
                batchChooseFolder: "폴더 선택…",
                batchRecursive: "하위 폴더 포함",
                batchScan: "다시 스캔",
                batchPatternLabel: "이름 템플릿:",
                batchPatternDefault: "기본 권장 형식 (자동)",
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
            // English 以及欧洲/中东/东南亚语种采用国际通用英文宿主 UI（预览内容已完整本地化为对应 14 国语言）
            return Strings(
                windowTitle: "AppLook · Cross-platform App Package Inspector",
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
                renameMenuSingle: "Rename Current File…",
                renameMenuBatch: "Batch Rename Folder…",
                renameMenuRevertLog: "Revert from Rename Log…",
                statusIdle: "Drop or open .apk / .aab / .ipa / .hap / .msix / .pkg / .ffpfsc / .nsp / .xci / game ISO & folders",
                openPanelMessage: "Select an application package, game image, or extracted game folder",
                parsingPrefix: "Inspecting: ",
                parseFailedPrefix: "Failed to parse: ",
                parseErrorTitle: "Unable to parse this package",
                pathLabel: "Path: ",
                welcomeReady: "AppLook is Ready",
                welcomeIntro: "Supports <strong>Spacebar Quick Look previews</strong> in <strong>RustyFiles</strong> and <strong>Finder</strong>, plus <strong>double-click inspection</strong> in this window.",
                welcomeBulletAssoc: "Click <strong>Associations…</strong> above to choose which formats open with AppLook on double-click (previous defaults are backed up automatically).",
                welcomeBulletExt: "Click <strong>QL Extensions</strong> to confirm both <code>AppLook Preview</code> and <code>AppLook Thumbnail</code> are enabled.",
                welcomeFeaturesTitle: "Deep Inspection (Bundled Offline LibChecker-Rules 3,000+ Rules)",
                welcomeAndroid: "<strong>Android (.apk / .aab / .apkm / .apks / .xapk)</strong>: ABI-tabbed native <code>.so</code> &amp; ELF 16KB alignment checks, clickable offline SDK encyclopedia, components &amp; <code>exported</code> flags, MultiDex, AGP version, and signing certs.",
                welcomeApple: "<strong>Apple (.ipa / .tipa / .xcarchive / .appex / .mobileprovision)</strong>: Mach-O architectures, FairPlay encryption &amp; PIE checks, clickable Frameworks details, iOS 17+ <code>PrivacyInfo.xcprivacy</code>, CgBI PNG decoding, and provisioning profiles.",
                welcomeOther: "<strong>HarmonyOS, Windows &amp; Console Games (.hap / .msix / .pkg / .ffpfsc / .nsp / .xci / .exfat / .xex / Game ISO &amp; Folders)</strong>: Inspect PS2/PS3/PS4/PS5 packages &amp; discs (cover art, trophies, OFC/FPKG, file list &amp; batch rename), Switch NSP/XCI, Wii U NUS, Xbox 360 STFS/XEX/ISO, plus HarmonyOS and Windows packages.",
                welcomeDropTitle: "Instant Preview",
                welcomeDropDesc: "Drag and drop any package file, console disc image, or extracted game folder into this window to inspect it immediately.",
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
                groupWindowsPkg: "Windows / Packages",
                batchWindowTitle: "Batch Rename Folder · AppLook",
                batchChooseFolder: "Choose Folder…",
                batchRecursive: "Include Subfolders",
                batchScan: "Rescan",
                batchPatternLabel: "Pattern:",
                batchPatternDefault: "Default Clean Format (Auto)",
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
