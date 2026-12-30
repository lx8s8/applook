using System;
using System.Globalization;

namespace AppLook.App
{
    internal sealed class AppStrings
    {
        public string WindowTitle { get; set; }
        public string BtnOpen { get; set; }
        public string BtnDiff { get; set; }
        public string BtnExport { get; set; }
        public string BtnAdbInstall { get; set; }
        public string BtnFileAssoc { get; set; }
        public string BtnIntegration { get; set; }
        public string BtnAbout { get; set; }
        public string AboutTitle { get; set; }
        public string AboutSubtitle { get; set; }
        public string AboutOpenGitHub { get; set; }
        public string StatusIdle { get; set; }
        public string ParsingPrefix { get; set; }
        public string ComparingPrefix { get; set; }
        public string ParseFailedPrefix { get; set; }
        public string DiffFailed { get; set; }
        public string ParseErrorTitle { get; set; }
        public string PathLabel { get; set; }
        public string CoreMissingTitle { get; set; }

        public string ExportIconPng { get; set; }
        public string ExportMarkdown { get; set; }
        public string ExportJson { get; set; }
        public string ExportedPrefix { get; set; }
        public string ExportFailedTitle { get; set; }
        public string NoIconTitle { get; set; }
        public string NoIconMessage { get; set; }

        public string OpenDialogTitle { get; set; }
        public string DiffPickSecondTitle { get; set; }
        public string DiffPickTwoTitle { get; set; }
        public string DiffNeedTwoMsg { get; set; }
        public string DropHintOverlay { get; set; }

        public string AdbInstallingPrefix { get; set; }
        public string AdbSuccessTitle { get; set; }
        public string AdbFailedTitle { get; set; }

        // 空状态拖放区
        public string EmptyDropTitle { get; set; }
        public string EmptyDropHint { get; set; }
        public string WelcomeActionOpen { get; set; }
        public string WelcomeActionDiff { get; set; }

        // WebView2 缺失回退
        public string WebViewMissingTitle { get; set; }
        public string WebViewMissingBody { get; set; }
        public string WebViewDownloadBtn { get; set; }

        // 文件关联弹窗
        public string AssocTitle { get; set; }
        public string AssocHint { get; set; }
        public string AssocMobileOnly { get; set; }
        public string AssocSelectAll { get; set; }
        public string AssocSelectNone { get; set; }
        public string AssocRefresh { get; set; }
        public string AssocApply { get; set; }
        public string AssocClose { get; set; }
        public string AssocNotLinked { get; set; }
        public string AssocCurrentPrefix { get; set; }
        public string AssocProgDesc { get; set; }
        public string AssocUpdatedOk { get; set; }
        public string AssocUpdateFailedPrefix { get; set; }
        public string AssocNoExe { get; set; }

        // Windows 集成设置弹窗
        public string IntTitle { get; set; }
        public string IntSubtitle { get; set; }
        public string IntQuickLookTitle { get; set; }
        public string IntPluginTitle { get; set; }
        public string IntThumbTitle { get; set; }
        public string IntRustyTitle { get; set; }
        public string IntCssTitle { get; set; }
        public string IntRefresh { get; set; }
        public string IntOpenFolder { get; set; }
        public string IntStartQuickLook { get; set; }
        public string IntDownloadQuickLook { get; set; }
        public string IntRegisterThumb { get; set; }
        public string IntRebuildThumbCache { get; set; }
        public string IntUnregisterThumb { get; set; }
        public string IntEnableRustyQl { get; set; }
        public string IntOpenCssFolder { get; set; }

        public string IntQlRunningOk { get; set; }
        public string IntQlElevatedWarn { get; set; }
        public string IntQlStopped { get; set; }
        public string IntQlNotInstalled { get; set; }
        public string IntPluginInstalled { get; set; }
        public string IntPluginMissing { get; set; }
        public string IntThumbRegistered { get; set; }
        public string IntThumbMissing { get; set; }
        public string IntRustyEnabled { get; set; }
        public string IntRustyDisabledWarn { get; set; }
        public string IntRustyNotFound { get; set; }
        public string IntRustyUpdatedMsg { get; set; }
        public string IntThumbRegOk { get; set; }
        public string IntThumbRegNoDll { get; set; }
        public string IntThumbUnregOk { get; set; }
        public string IntCssDesc { get; set; }
    }

    internal static class L10n
    {
        public static string PreferredLocaleTag { get; } = CultureInfo.CurrentUICulture?.Name ?? "en-US";

        // 判断当前系统界面是否为中文环境
        public static bool IsZh { get; } = PreferredLocaleTag.StartsWith("zh", StringComparison.OrdinalIgnoreCase);

        public static AppStrings Current { get; } = Resolve(PreferredLocaleTag);

        private static AppStrings Resolve(string raw)
        {
            var norm = (raw ?? "en").Replace('_', '-').ToLowerInvariant();
            if (norm.StartsWith("zh"))
            {
                if (norm.Contains("hant") || norm.Contains("-tw") || norm.Contains("-hk") || norm.Contains("-mo"))
                    return ZhHant();
                return ZhHans();
            }
            if (norm.StartsWith("ja")) return Ja();
            if (norm.StartsWith("ko")) return Ko();
            return En();
        }

        private static AppStrings ZhHans() => new AppStrings
        {
            WindowTitle = "AppLook",
            BtnOpen = "打开…",
            BtnDiff = "对比…",
            BtnExport = "导出 ▾",
            BtnAdbInstall = "ADB 安装",
            BtnFileAssoc = "文件关联…",
            BtnIntegration = "集成设置…",
            BtnAbout = "关于",
            AboutTitle = "关于 AppLook",
            AboutSubtitle = "应用安装包与主机游戏包快速预览工具",
            AboutOpenGitHub = "访问 GitHub",
            StatusIdle = "",
            ParsingPrefix = "正在解析：",
            ComparingPrefix = "正在对比：",
            ParseFailedPrefix = "解析失败：",
            DiffFailed = "对比解析失败",
            ParseErrorTitle = "无法解析该应用包",
            PathLabel = "路径：",
            CoreMissingTitle = "未找到 applook_core.dll",

            ExportIconPng = "导出图标 (.png)    Ctrl+I",
            ExportMarkdown = "导出报告 (.md)    Ctrl+E",
            ExportJson = "导出数据 (.json)    Ctrl+J",
            ExportedPrefix = "已导出：",
            ExportFailedTitle = "导出失败",
            NoIconTitle = "未找到图标",
            NoIconMessage = "该应用包未包含可提取的图标。",

            OpenDialogTitle = "选择应用包（选择 2 个文件进入对比）",
            DiffPickSecondTitle = "选择与「{0}」对比的应用包",
            DiffPickTwoTitle = "选择两个应用包（旧包 vs 新包）",
            DiffNeedTwoMsg = "请同时选择两个应用包文件。",
            DropHintOverlay = "松开鼠标打开",

            AdbInstallingPrefix = "正在安装 ",
            AdbSuccessTitle = "ADB 安装成功",
            AdbFailedTitle = "ADB 安装失败",

            EmptyDropTitle = "拖入应用包文件",
            EmptyDropHint = "拖入 1 个文件查看，拖入 2 个文件对比",
            WelcomeActionOpen = "打开文件…",
            WelcomeActionDiff = "对比两个文件…",

            WebViewMissingTitle = "未检测到 Microsoft Edge WebView2 运行时",
            WebViewMissingBody = "需要 Microsoft Edge WebView2 运行时以渲染预览视图，安装后重启即可。",
            WebViewDownloadBtn = "下载 WebView2 运行时",

            AssocTitle = "文件关联设置",
            AssocHint = "勾选双击时用 AppLook 打开的格式（仅影响当前用户，无需管理员权限）：",
            AssocMobileOnly = "仅选移动包",
            AssocSelectAll = "全选",
            AssocSelectNone = "全不选",
            AssocRefresh = "刷新",
            AssocApply = "应用",
            AssocClose = "关闭",
            AssocNotLinked = "未关联",
            AssocCurrentPrefix = "当前：",
            AssocProgDesc = "AppLook 应用包",
            AssocUpdatedOk = "已更新文件关联。",
            AssocUpdateFailedPrefix = "更新失败：",
            AssocNoExe = "无法定位 AppLook.exe 路径。",

            IntTitle = "集成设置",
            IntSubtitle = "系统集成与预览组件状态：",
            IntQuickLookTitle = "1. QL-Win / QuickLook",
            IntPluginTitle = "2. QuickLook.Plugin.AppLook",
            IntThumbTitle = "3. 文件缩略图扩展",
            IntRustyTitle = "4. RustyFiles",
            IntCssTitle = "5. 自定义样式",
            IntRefresh = "刷新",
            IntOpenFolder = "打开目录",
            IntStartQuickLook = "启动 QuickLook",
            IntDownloadQuickLook = "下载 QuickLook",
            IntRegisterThumb = "注册 / 修复缩略图",
            IntRebuildThumbCache = "清理缓存并重启资源管理器",
            IntUnregisterThumb = "卸载缩略图",
            IntEnableRustyQl = "开启 QuickLook 预览",
            IntOpenCssFolder = "打开目录",

            IntQlRunningOk = "运行正常",
            IntQlElevatedWarn = "QuickLook 当前以管理员权限运行，可能导致 RustyFiles 无法调用预览。请从托盘退出后以普通权限重启。",
            IntQlStopped = "已安装但未运行。",
            IntQlNotInstalled = "未检测到 QL-Win/QuickLook。",
            IntPluginInstalled = "已安装 v{0}：{1}",
            IntPluginMissing = "未在 QuickLook 插件目录检测到插件。",
            IntThumbRegistered = "已注册：{0}",
            IntThumbMissing = "未注册或 DLL 不存在。",
            IntRustyEnabled = "已开启空格调用 QuickLook",
            IntRustyDisabledWarn = "未开启空格调用 QuickLook（当前使用 RustyFiles 默认预览）。",
            IntRustyNotFound = "未检测到 RustyFiles 配置文件。",
            IntRustyUpdatedMsg = "已开启 QuickLook 预览，重启 RustyFiles 后生效。",
            IntThumbRegOk = "已注册缩略图扩展。",
            IntThumbRegNoDll = "未找到 applook_thumb.dll。",
            IntThumbUnregOk = "已卸载缩略图扩展。",
            IntCssDesc = "自定义样式路径：{0}\\custom.css"
        };

        private static AppStrings ZhHant() => new AppStrings
        {
            WindowTitle = "AppLook",
            BtnOpen = "開啟…",
            BtnDiff = "對比…",
            BtnExport = "匯出 ▾",
            BtnAdbInstall = "ADB 安裝",
            BtnFileAssoc = "檔案關聯…",
            BtnIntegration = "整合設定…",
            BtnAbout = "關於",
            AboutTitle = "關於 AppLook",
            AboutSubtitle = "應用安裝包與主機遊戲包快速預覽工具",
            AboutOpenGitHub = "前往 GitHub",
            StatusIdle = "",
            ParsingPrefix = "正在解析：",
            ComparingPrefix = "正在對比：",
            ParseFailedPrefix = "解析失敗：",
            DiffFailed = "對比失敗",
            ParseErrorTitle = "無法解析此應用包",
            PathLabel = "路徑：",
            CoreMissingTitle = "找不到 applook_core.dll",

            ExportIconPng = "匯出圖示 (.png)    Ctrl+I",
            ExportMarkdown = "匯出報告 (.md)    Ctrl+E",
            ExportJson = "匯出資料 (.json)    Ctrl+J",
            ExportedPrefix = "已匯出：",
            ExportFailedTitle = "匯出失敗",
            NoIconTitle = "找不到圖示",
            NoIconMessage = "此應用包未包含可擷取的圖示。",

            OpenDialogTitle = "選擇應用包（選擇 2 個檔案進入對比）",
            DiffPickSecondTitle = "選擇與「{0}」對比的應用包",
            DiffPickTwoTitle = "選擇兩個應用包（舊包 vs 新包）",
            DiffNeedTwoMsg = "請同時選擇兩個應用包檔案。",
            DropHintOverlay = "放開滑鼠開啟",

            AdbInstallingPrefix = "正在安裝 ",
            AdbSuccessTitle = "ADB 安裝成功",
            AdbFailedTitle = "ADB 安裝失敗",

            EmptyDropTitle = "拖入應用包檔案",
            EmptyDropHint = "拖入 1 個檔案檢視，拖入 2 個檔案對比",
            WelcomeActionOpen = "開啟檔案…",
            WelcomeActionDiff = "對比兩個檔案…",

            WebViewMissingTitle = "未偵測到 Microsoft Edge WebView2 執行階段",
            WebViewMissingBody = "需要 Microsoft Edge WebView2 執行階段以算繪預覽檢視，安裝後重啟即可。",
            WebViewDownloadBtn = "下載 WebView2 執行階段",

            AssocTitle = "檔案關聯設定",
            AssocHint = "勾選雙擊時以 AppLook 開啟的格式（僅影響目前使用者，無需管理員權限）：",
            AssocMobileOnly = "僅選行動包",
            AssocSelectAll = "全選",
            AssocSelectNone = "全不選",
            AssocRefresh = "重新整理",
            AssocApply = "套用",
            AssocClose = "關閉",
            AssocNotLinked = "未關聯",
            AssocCurrentPrefix = "目前：",
            AssocProgDesc = "AppLook 應用包",
            AssocUpdatedOk = "已更新檔案關聯。",
            AssocUpdateFailedPrefix = "更新失敗：",
            AssocNoExe = "無法定位 AppLook.exe 路徑。",

            IntTitle = "整合設定",
            IntSubtitle = "系統整合與預覽元件狀態：",
            IntQuickLookTitle = "1. QL-Win / QuickLook",
            IntPluginTitle = "2. QuickLook.Plugin.AppLook",
            IntThumbTitle = "3. 檔案縮圖擴充",
            IntRustyTitle = "4. RustyFiles",
            IntCssTitle = "5. 自訂樣式",
            IntRefresh = "重新整理",
            IntOpenFolder = "開啟目錄",
            IntStartQuickLook = "啟動 QuickLook",
            IntDownloadQuickLook = "下載 QuickLook",
            IntRegisterThumb = "註冊 / 修復縮圖",
            IntRebuildThumbCache = "清理快取並重啟檔案總管",
            IntUnregisterThumb = "解除安裝縮圖",
            IntEnableRustyQl = "開啟 QuickLook 預覽",
            IntOpenCssFolder = "開啟目錄",

            IntQlRunningOk = "運作正常",
            IntQlElevatedWarn = "QuickLook 目前以管理員權限執行，可能導致 RustyFiles 無法呼叫預覽。請從系統匣結束後以一般權限重啟。",
            IntQlStopped = "已安裝但未執行。",
            IntQlNotInstalled = "未偵測到 QL-Win/QuickLook。",
            IntPluginInstalled = "已安裝 v{0}：{1}",
            IntPluginMissing = "未在 QuickLook 外掛目錄偵測到外掛。",
            IntThumbRegistered = "已註冊：{0}",
            IntThumbMissing = "未註冊或 DLL 不存在。",
            IntRustyEnabled = "已開啟空白鍵呼叫 QuickLook",
            IntRustyDisabledWarn = "未開啟空白鍵呼叫 QuickLook（目前使用 RustyFiles 預設預覽）。",
            IntRustyNotFound = "未偵測到 RustyFiles 設定檔。",
            IntRustyUpdatedMsg = "已開啟 QuickLook 預覽，重啟 RustyFiles 後生效。",
            IntThumbRegOk = "已註冊縮圖擴充。",
            IntThumbRegNoDll = "找不到 applook_thumb.dll。",
            IntThumbUnregOk = "已解除安裝縮圖擴充。",
            IntCssDesc = "自訂樣式路徑：{0}\\custom.css"
        };

        private static AppStrings Ja() => new AppStrings
        {
            WindowTitle = "AppLook",
            BtnOpen = "開く…",
            BtnDiff = "比較…",
            BtnExport = "書き出し ▾",
            BtnAdbInstall = "ADB インストール",
            BtnFileAssoc = "関連付け…",
            BtnIntegration = "連携設定…",
            BtnAbout = "概要",
            AboutTitle = "AppLook について",
            AboutSubtitle = "アプリ・ゲームパッケージ向けクイックプレビューツール",
            AboutOpenGitHub = "GitHub を開く",
            StatusIdle = "",
            ParsingPrefix = "解析中: ",
            ComparingPrefix = "比較中: ",
            ParseFailedPrefix = "解析失敗: ",
            DiffFailed = "比較失敗",
            ParseErrorTitle = "パッケージを解析できません",
            PathLabel = "パス: ",
            CoreMissingTitle = "applook_core.dll が見つかりません",

            ExportIconPng = "アイコン (.png)    Ctrl+I",
            ExportMarkdown = "レポート (.md)    Ctrl+E",
            ExportJson = "データ (.json)    Ctrl+J",
            ExportedPrefix = "保存済み: ",
            ExportFailedTitle = "書き出し失敗",
            NoIconTitle = "アイコンなし",
            NoIconMessage = "抽出可能なアイコンが含まれていません。",

            OpenDialogTitle = "パッケージを選択（2件選択で比較）",
            DiffPickSecondTitle = "{0} と比較するパッケージを選択",
            DiffPickTwoTitle = "比較する 2 つのパッケージを選択",
            DiffNeedTwoMsg = "2 つのパッケージを選択してください。",
            DropHintOverlay = "ドロップして開く",

            AdbInstallingPrefix = "インストール中: ",
            AdbSuccessTitle = "ADB インストール完了",
            AdbFailedTitle = "ADB インストール失敗",

            EmptyDropTitle = "パッケージファイルをドロップ",
            EmptyDropHint = "1 件ドロップで表示、2 件ドロップで比較",
            WelcomeActionOpen = "ファイルを開く…",
            WelcomeActionDiff = "2件を比較…",

            WebViewMissingTitle = "Microsoft Edge WebView2 ランタイムが見つかりません",
            WebViewMissingBody = "プレビュー表示には Microsoft Edge WebView2 ランタイムが必要です。",
            WebViewDownloadBtn = "WebView2 をダウンロード",

            AssocTitle = "ファイル関連付け",
            AssocHint = "ダブルクリックで AppLook で開く形式を選択（HKCU・管理者不要）：",
            AssocMobileOnly = "モバイルのみ",
            AssocSelectAll = "すべて選択",
            AssocSelectNone = "すべて解除",
            AssocRefresh = "更新",
            AssocApply = "適用",
            AssocClose = "閉じる",
            AssocNotLinked = "未関連付け",
            AssocCurrentPrefix = "現在: ",
            AssocProgDesc = "AppLook パッケージ",
            AssocUpdatedOk = "関連付けを更新しました。",
            AssocUpdateFailedPrefix = "更新失敗: ",
            AssocNoExe = "AppLook.exe のパスを取得できません。",

            IntTitle = "連携設定",
            IntSubtitle = "QuickLook、プラグイン、サムネイル、RustyFiles の状態：",
            IntQuickLookTitle = "1. QL-Win / QuickLook",
            IntPluginTitle = "2. QuickLook.Plugin.AppLook",
            IntThumbTitle = "3. サムネイル拡張 (applook_thumb.dll)",
            IntRustyTitle = "4. RustyFiles",
            IntCssTitle = "5. カスタムスタイル (custom.css)",
            IntRefresh = "更新",
            IntOpenFolder = "フォルダを開く",
            IntStartQuickLook = "QuickLook を起動",
            IntDownloadQuickLook = "QuickLook を取得",
            IntRegisterThumb = "サムネイル登録 / 修復",
            IntRebuildThumbCache = "キャッシュ削除 & エクスプローラー再起動",
            IntUnregisterThumb = "登録解除",
            IntEnableRustyQl = "space_quicklook を有効化",
            IntOpenCssFolder = "フォルダを開く",

            IntQlRunningOk = "正常稼働中（通常権限）",
            IntQlElevatedWarn = "QuickLook が管理者権限で実行されています。トレイから終了し、通常権限で再起動してください。",
            IntQlStopped = "インストール済み・未起動。",
            IntQlNotInstalled = "QL-Win/QuickLook が見つかりません。",
            IntPluginInstalled = "v{0} インストール済み: {1}",
            IntPluginMissing = "プラグインが見つかりません。",
            IntThumbRegistered = "登録済み: {0}",
            IntThumbMissing = "未登録または DLL 不足。",
            IntRustyEnabled = "space_quicklook = true",
            IntRustyDisabledWarn = "space_quicklook = false（標準 DirectLook が有効です）。",
            IntRustyNotFound = "RustyFiles 設定が見つかりません。",
            IntRustyUpdatedMsg = "settings.toml の space_quicklook を true に変更しました。RustyFiles を再起動してください。",
            IntThumbRegOk = "サムネイル拡張を登録しました。",
            IntThumbRegNoDll = "applook_thumb.dll が見つかりません。",
            IntThumbUnregOk = "サムネイル拡張を解除しました。",
            IntCssDesc = "スタイルファイル: {0}\\custom.css"
        };

        private static AppStrings Ko() => new AppStrings
        {
            WindowTitle = "AppLook",
            BtnOpen = "열기…",
            BtnDiff = "비교…",
            BtnExport = "내보내기 ▾",
            BtnAdbInstall = "ADB 설치",
            BtnFileAssoc = "파일 연결…",
            BtnIntegration = "연동 설정…",
            BtnAbout = "정보",
            AboutTitle = "AppLook 정보",
            AboutSubtitle = "앱 및 게임 패키지 빠른 미리보기 도구",
            AboutOpenGitHub = "GitHub 열기",
            StatusIdle = "",
            ParsingPrefix = "분석 중: ",
            ComparingPrefix = "비교 중: ",
            ParseFailedPrefix = "분석 실패: ",
            DiffFailed = "비교 실패",
            ParseErrorTitle = "패키지를 분석할 수 없습니다",
            PathLabel = "경로: ",
            CoreMissingTitle = "applook_core.dll을 찾을 수 없습니다",

            ExportIconPng = "아이콘 (.png)    Ctrl+I",
            ExportMarkdown = "보고서 (.md)    Ctrl+E",
            ExportJson = "데이터 (.json)    Ctrl+J",
            ExportedPrefix = "내보냄: ",
            ExportFailedTitle = "내보내기 실패",
            NoIconTitle = "아이콘 없음",
            NoIconMessage = "추출할 수 있는 아이콘이 없습니다.",

            OpenDialogTitle = "패키지 선택 (2개 선택 시 비교)",
            DiffPickSecondTitle = "{0}와 비교할 패키지 선택",
            DiffPickTwoTitle = "비교할 2개의 패키지 선택",
            DiffNeedTwoMsg = "패키지 파일 2개를 선택하세요.",
            DropHintOverlay = "여기에 놓아 열기",

            AdbInstallingPrefix = "설치 중: ",
            AdbSuccessTitle = "ADB 설치 성공",
            AdbFailedTitle = "ADB 설치 실패",

            EmptyDropTitle = "패키지 파일을 끌어다 놓으세요",
            EmptyDropHint = "1개 드롭 시 보기, 2개 드롭 시 비교",
            WelcomeActionOpen = "파일 열기…",
            WelcomeActionDiff = "두 파일 비교…",

            WebViewMissingTitle = "Microsoft Edge WebView2 런타임이 없습니다",
            WebViewMissingBody = "미리보기를 표시하려면 Microsoft Edge WebView2 런타임이 필요합니다.",
            WebViewDownloadBtn = "WebView2 다운로드",

            AssocTitle = "파일 연결 설정",
            AssocHint = "더블클릭 시 AppLook으로 열 형식을 선택하세요 (HKCU, 관리자 불필요):",
            AssocMobileOnly = "모바일만",
            AssocSelectAll = "전체 선택",
            AssocSelectNone = "전체 해제",
            AssocRefresh = "새로 고침",
            AssocApply = "적용",
            AssocClose = "닫기",
            AssocNotLinked = "연결 안 됨",
            AssocCurrentPrefix = "현재: ",
            AssocProgDesc = "AppLook 패키지",
            AssocUpdatedOk = "파일 연결이 업데이트되었습니다.",
            AssocUpdateFailedPrefix = "업데이트 실패: ",
            AssocNoExe = "AppLook.exe 경로를 찾을 수 없습니다.",

            IntTitle = "연동 설정",
            IntSubtitle = "QuickLook, 플러그인, 썸네일 및 RustyFiles 상태:",
            IntQuickLookTitle = "1. QL-Win / QuickLook",
            IntPluginTitle = "2. QuickLook.Plugin.AppLook",
            IntThumbTitle = "3. 썸네일 확장 (applook_thumb.dll)",
            IntRustyTitle = "4. RustyFiles",
            IntCssTitle = "5. 사용자 스타일 (custom.css)",
            IntRefresh = "새로 고침",
            IntOpenFolder = "폴더 열기",
            IntStartQuickLook = "QuickLook 실행",
            IntDownloadQuickLook = "QuickLook 다운로드",
            IntRegisterThumb = "썸네일 등록 / 복구",
            IntRebuildThumbCache = "캐시 삭제 및 탐색기 재시작",
            IntUnregisterThumb = "썸네일 제거",
            IntEnableRustyQl = "space_quicklook 켜기",
            IntOpenCssFolder = "폴더 열기",

            IntQlRunningOk = "정상 실행 중 (일반 권한)",
            IntQlElevatedWarn = "QuickLook이 관리자 권한으로 실행 중입니다. 트레이에서 종료 후 일반 권한으로 다시 실행하세요.",
            IntQlStopped = "설치됨 (미실행).",
            IntQlNotInstalled = "QL-Win/QuickLook 미설치.",
            IntPluginInstalled = "v{0} 설치됨: {1}",
            IntPluginMissing = "플러그인을 찾을 수 없습니다.",
            IntThumbRegistered = "등록됨: {0}",
            IntThumbMissing = "미등록 또는 DLL 없음.",
            IntRustyEnabled = "space_quicklook = true",
            IntRustyDisabledWarn = "space_quicklook = false (기본 DirectLook 사용 중).",
            IntRustyNotFound = "RustyFiles 설정 없음.",
            IntRustyUpdatedMsg = "settings.toml의 space_quicklook을 true로 변경했습니다. RustyFiles를 재시작하세요.",
            IntThumbRegOk = "썸네일 확장이 등록되었습니다.",
            IntThumbRegNoDll = "applook_thumb.dll을 찾을 수 없습니다.",
            IntThumbUnregOk = "썸네일 확장이 제거되었습니다.",
            IntCssDesc = "스타일 경로: {0}\\custom.css"
        };

        private static AppStrings En() => new AppStrings
        {
            WindowTitle = "AppLook",
            BtnOpen = "Open…",
            BtnDiff = "Diff…",
            BtnExport = "Export ▾",
            BtnAdbInstall = "ADB Install",
            BtnFileAssoc = "File Associations…",
            BtnIntegration = "Integration…",
            BtnAbout = "About",
            AboutTitle = "About AppLook",
            AboutSubtitle = "Instant preview & inspector for app and game packages",
            AboutOpenGitHub = "Open GitHub",
            StatusIdle = "",
            ParsingPrefix = "Inspecting: ",
            ComparingPrefix = "Comparing: ",
            ParseFailedPrefix = "Failed to inspect: ",
            DiffFailed = "Diff Failed",
            ParseErrorTitle = "Unable to Inspect Package",
            PathLabel = "Path: ",
            CoreMissingTitle = "applook_core.dll not found",

            ExportIconPng = "Icon (.png)    Ctrl+I",
            ExportMarkdown = "Report (.md)    Ctrl+E",
            ExportJson = "Data (.json)    Ctrl+J",
            ExportedPrefix = "Exported: ",
            ExportFailedTitle = "Export Failed",
            NoIconTitle = "No Icon Available",
            NoIconMessage = "This package does not contain an extractable icon.",

            OpenDialogTitle = "Select Package (select 2 files to Diff)",
            DiffPickSecondTitle = "Select package to compare with {0}",
            DiffPickTwoTitle = "Select two packages (Old vs New)",
            DiffNeedTwoMsg = "Please select two package files.",
            DropHintOverlay = "Drop to open",

            AdbInstallingPrefix = "Installing ",
            AdbSuccessTitle = "ADB Install Succeeded",
            AdbFailedTitle = "ADB Install Failed",

            EmptyDropTitle = "Drop Package Files Here",
            EmptyDropHint = "Drop 1 file to inspect, or 2 files to compare",
            WelcomeActionOpen = "Open File…",
            WelcomeActionDiff = "Compare Two Files…",

            WebViewMissingTitle = "Microsoft Edge WebView2 Runtime Not Found",
            WebViewMissingBody = "Microsoft Edge WebView2 Runtime is required to render previews.",
            WebViewDownloadBtn = "Download WebView2",

            AssocTitle = "File Associations",
            AssocHint = "Select formats to open with AppLook on double-click (HKCU, no admin required):",
            AssocMobileOnly = "Mobile Only",
            AssocSelectAll = "Select All",
            AssocSelectNone = "Clear All",
            AssocRefresh = "Refresh",
            AssocApply = "Apply",
            AssocClose = "Close",
            AssocNotLinked = "Unassigned",
            AssocCurrentPrefix = "Current: ",
            AssocProgDesc = "AppLook Package",
            AssocUpdatedOk = "File associations updated.",
            AssocUpdateFailedPrefix = "Update failed: ",
            AssocNoExe = "Unable to locate AppLook.exe.",

            IntTitle = "Integration",
            IntSubtitle = "QuickLook, plugin, thumbnails, and RustyFiles status:",
            IntQuickLookTitle = "1. QL-Win / QuickLook",
            IntPluginTitle = "2. QuickLook.Plugin.AppLook",
            IntThumbTitle = "3. Shell Thumbnail Provider (applook_thumb.dll)",
            IntRustyTitle = "4. RustyFiles",
            IntCssTitle = "5. Custom CSS (custom.css)",
            IntRefresh = "Refresh",
            IntOpenFolder = "Open Folder",
            IntStartQuickLook = "Start QuickLook",
            IntDownloadQuickLook = "Get QuickLook",
            IntRegisterThumb = "Register / Repair Thumbnails",
            IntRebuildThumbCache = "Clear Cache & Restart Explorer",
            IntUnregisterThumb = "Unregister Thumbnails",
            IntEnableRustyQl = "Enable space_quicklook",
            IntOpenCssFolder = "Open Folder",

            IntQlRunningOk = "Running (standard user integrity)",
            IntQlElevatedWarn = "QuickLook is running as Administrator; standard-user RustyFiles cannot reach its pipe. Quit it from the tray and relaunch normally.",
            IntQlStopped = "Installed, not running.",
            IntQlNotInstalled = "QL-Win/QuickLook not detected.",
            IntPluginInstalled = "Installed v{0}: {1}",
            IntPluginMissing = "Plugin not found in QuickLook plugin directory.",
            IntThumbRegistered = "Registered: {0}",
            IntThumbMissing = "Not registered or DLL missing.",
            IntRustyEnabled = "space_quicklook = true",
            IntRustyDisabledWarn = "space_quicklook = false (Spacebar uses built-in DirectLook).",
            IntRustyNotFound = "RustyFiles config not found.",
            IntRustyUpdatedMsg = "Updated space_quicklook = true in settings.toml. Restart RustyFiles to apply.",
            IntThumbRegOk = "Thumbnail extension registered.",
            IntThumbRegNoDll = "applook_thumb.dll not found.",
            IntThumbUnregOk = "Thumbnail extension unregistered.",
            IntCssDesc = "Custom CSS path: {0}\\custom.css"
        };
    }
}
