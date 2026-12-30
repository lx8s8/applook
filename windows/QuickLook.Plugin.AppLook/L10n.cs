using System;
using System.Globalization;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// Windows QuickLook 插件多语言本地化（自动跟随系统 CultureInfo.CurrentUICulture）
    /// </summary>
    internal sealed class UiStrings
    {
        public bool PreferZhDesc { get; set; }

        public string BtnFileAssoc { get; set; }
        public string BtnAbout { get; set; }
        public string AboutTitle { get; set; }
        public string AboutSubtitle { get; set; }
        public string AboutOpenGitHub { get; set; }
        public string Version { get; set; }
        public string Size { get; set; }
        public string MinOs { get; set; }
        public string TargetOs { get; set; }
        public string CompileSdk { get; set; }
        public string Publisher { get; set; }
        public string ExtensionType { get; set; }
        public string Page16kb { get; set; }
        public string DexFiles { get; set; }

        public string DetectedRulesTitle { get; set; }
        public string ClickRuleHint { get; set; }
        public string Description { get; set; }
        public string MachoTitle { get; set; }
        public string Executable { get; set; }
        public string ArchSlices { get; set; }
        public string Encryption { get; set; }
        public string FairPlayEncrypted { get; set; }
        public string Decrypted { get; set; }
        public string PieEnabled { get; set; }
        public string PieDisabled { get; set; }
        public string Runtime { get; set; }
        public string LinkedDylibs { get; set; }

        public string NativeLibsAndroid { get; set; }
        public string NativeLibsApple { get; set; }
        public string UnitLibs { get; set; }
        public string UnitArchs { get; set; }
        public string UnitGroups { get; set; }
        public string TotalPrefix { get; set; }
        public string SwitchToPrefix { get; set; }

        public string AndroidComponentsTitle { get; set; }
        public string ComponentCounts { get; set; }
        public string ManifestFlags { get; set; }
        public string ComponentsDetail { get; set; }

        public string EmbeddedExtTitle { get; set; }
        public string PrivacyManifestTitle { get; set; }
        public string TrackingTrue { get; set; }
        public string TrackingDomains { get; set; }
        public string CollectedData { get; set; }
        public string UrlSchemesTitle { get; set; }
        public string BackgroundModes { get; set; }
        public string QuerySchemes { get; set; }
        public string AabModules { get; set; }
        public string SplitApks { get; set; }
        public string CertificatesTitle { get; set; }
        public string CertSubject { get; set; }
        public string CertIssuer { get; set; }
        public string CertValidity { get; set; }
        public string ExtraFields { get; set; }
        public string FeaturesRequired { get; set; }
        public string FeaturesOptional { get; set; }
        public string PermissionsTitle { get; set; }
        public string FileInfoTitle { get; set; }
        public string PackageType { get; set; }
        public string FileName { get; set; }
        public string FileSize { get; set; }
        public string ModifiedAt { get; set; }
        public string SupportedLocales { get; set; }
        public string LocalesTotal { get; set; }

        // 库详情弹窗
        public string DetailWindowSuffix { get; set; }
        public string DevTeamPrefix { get; set; }
        public string RulesetPrefix { get; set; }
        public string NoDescFallback { get; set; }
        public string MatchedItemsTitle { get; set; }
        public string ContributorsPrefix { get; set; }
        public string OpenWebsite { get; set; }
        public string CopyLink { get; set; }
        public string Copied { get; set; }
        public string Close { get; set; }
        public string TooltipDetail { get; set; }

        // 文件关联弹窗
        public string AssocTitle { get; set; }
        public string AssocHint { get; set; }
        public string AssocMobileOnly { get; set; }
        public string AssocSelectAll { get; set; }
        public string AssocSelectNone { get; set; }
        public string AssocApply { get; set; }
        public string AssocNoExe { get; set; }
        public string AssocProgDesc { get; set; }
        public string AssocUpdatedOk { get; set; }
        public string AssocUpdateFailedPrefix { get; set; }
    }

    internal static class L10n
    {
        public static UiStrings Current { get; } = Resolve(CultureInfo.CurrentUICulture?.Name ?? "en");

        private static UiStrings Resolve(string raw)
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

        private static UiStrings ZhHans() => new UiStrings
        {
            PreferZhDesc = true,
            BtnFileAssoc = "文件关联…",
            BtnAbout = "关于",
            AboutTitle = "关于 AppLook",
            AboutSubtitle = "应用安装包与主机游戏包快速预览工具",
            AboutOpenGitHub = "访问 GitHub",
            Version = "版本",
            Size = "大小",
            MinOs = "最低系统",
            TargetOs = "目标系统",
            CompileSdk = "编译 SDK",
            Publisher = "发布者 / 团队",
            ExtensionType = "扩展点",
            Page16kb = "16KB 页对齐",
            DexFiles = "DEX 数量",
            DetectedRulesTitle = "框架与 SDK",
            ClickRuleHint = "点击查看详情",
            Description = "简介",
            MachoTitle = "Mach-O 二进制信息",
            Executable = "可执行文件",
            ArchSlices = "支持架构",
            Encryption = "FairPlay 加密",
            FairPlayEncrypted = "已加密 (App Store)",
            Decrypted = "未加密 / 已解密",
            PieEnabled = "已启用 ✓",
            PieDisabled = "未启用 ⚠",
            Runtime = "运行时",
            LinkedDylibs = "动态链接库",
            NativeLibsAndroid = "原生库",
            NativeLibsApple = "内嵌框架与动态库",
            UnitLibs = "个库",
            UnitArchs = "种架构",
            UnitGroups = "类",
            TotalPrefix = "共",
            SwitchToPrefix = "切换到",
            AndroidComponentsTitle = "Android 组件与清单",
            ComponentCounts = "组件数量",
            ManifestFlags = "清单标志",
            ComponentsDetail = "组件明细",
            EmbeddedExtTitle = "内嵌扩展 / Watch",
            PrivacyManifestTitle = "iOS 隐私清单",
            TrackingTrue = "true（跨应用追踪）",
            TrackingDomains = "追踪域名",
            CollectedData = "收集数据类型",
            UrlSchemesTitle = "URL Schemes 与后台能力",
            BackgroundModes = "后台模式",
            QuerySchemes = "查询白名单",
            AabModules = "AAB 模块",
            SplitApks = "内嵌分包",
            CertificatesTitle = "签名证书",
            CertSubject = "证书主体",
            CertIssuer = "颁发者",
            CertValidity = "有效期",
            ExtraFields = "附加信息",
            FeaturesRequired = "必需特性",
            FeaturesOptional = "可选特性",
            PermissionsTitle = "权限清单",
            FileInfoTitle = "文件信息",
            PackageType = "包类型",
            FileName = "文件名",
            FileSize = "文件大小",
            ModifiedAt = "修改时间",
            SupportedLocales = "支持语言",
            LocalesTotal = "种语言",
            DetailWindowSuffix = "库详情",
            DevTeamPrefix = "开发团队：",
            RulesetPrefix = "规则库：",
            NoDescFallback = "暂无详细说明（来自离线规则库）。",
            MatchedItemsTitle = "本包命中项",
            ContributorsPrefix = "规则贡献者：",
            OpenWebsite = "打开项目官网",
            CopyLink = "复制链接",
            Copied = "已复制 ✓",
            Close = "关闭",
            TooltipDetail = "点击查看详情",
            AssocTitle = "文件关联设置 · AppLook",
            AssocHint = "勾选双击时直接用 AppLook 预览的格式（仅影响当前用户，无需管理员权限）：",
            AssocMobileOnly = "仅选移动包",
            AssocSelectAll = "全选",
            AssocSelectNone = "全不选",
            AssocApply = "应用",
            AssocNoExe = "无法定位 QuickLook.exe 路径，更新失败。",
            AssocProgDesc = "AppLook 应用安装包",
            AssocUpdatedOk = "✓ 已更新文件关联！",
            AssocUpdateFailedPrefix = "更新失败："
        };

        private static UiStrings ZhHant() => new UiStrings
        {
            PreferZhDesc = true,
            BtnFileAssoc = "檔案關聯…",
            BtnAbout = "關於",
            AboutTitle = "關於 AppLook",
            AboutSubtitle = "應用安裝包與主機遊戲包快速預覽工具",
            AboutOpenGitHub = "前往 GitHub",
            Version = "版本",
            Size = "大小",
            MinOs = "最低系統",
            TargetOs = "目標系統",
            CompileSdk = "編譯 SDK",
            Publisher = "發佈者 / 團隊",
            ExtensionType = "擴充點",
            Page16kb = "16KB 頁對齊",
            DexFiles = "DEX 數量",
            DetectedRulesTitle = "框架與 SDK",
            ClickRuleHint = "點擊檢視詳情",
            Description = "簡介",
            MachoTitle = "Mach-O 二進位資訊",
            Executable = "可執行檔",
            ArchSlices = "支援架構",
            Encryption = "FairPlay 加密",
            FairPlayEncrypted = "已加密 (App Store)",
            Decrypted = "未加密 / 已解密",
            PieEnabled = "已啟用 ✓",
            PieDisabled = "未啟用 ⚠",
            Runtime = "執行環境",
            LinkedDylibs = "動態連結函式庫",
            NativeLibsAndroid = "原生函式庫",
            NativeLibsApple = "內嵌框架與動態庫",
            UnitLibs = "個庫",
            UnitArchs = "種架構",
            UnitGroups = "類",
            TotalPrefix = "共",
            SwitchToPrefix = "切換至",
            AndroidComponentsTitle = "Android 元件與清單",
            ComponentCounts = "元件數量",
            ManifestFlags = "清單旗標",
            ComponentsDetail = "元件明細",
            EmbeddedExtTitle = "內嵌擴充 / Watch",
            PrivacyManifestTitle = "iOS 隱私權清單",
            TrackingTrue = "true（跨應用追蹤）",
            TrackingDomains = "追蹤網域",
            CollectedData = "蒐集資料類型",
            UrlSchemesTitle = "URL Schemes 與背景能力",
            BackgroundModes = "背景模式",
            QuerySchemes = "查詢白名單",
            AabModules = "AAB 模組",
            SplitApks = "內嵌分包",
            CertificatesTitle = "簽章憑證",
            CertSubject = "憑證主體",
            CertIssuer = "簽發者",
            CertValidity = "有效期",
            ExtraFields = "附加資訊",
            FeaturesRequired = "必要功能",
            FeaturesOptional = "可選功能",
            PermissionsTitle = "權限清單",
            FileInfoTitle = "檔案資訊",
            PackageType = "封裝類型",
            FileName = "檔案名稱",
            FileSize = "檔案大小",
            ModifiedAt = "修改時間",
            SupportedLocales = "支援語言",
            LocalesTotal = "種語言",
            DetailWindowSuffix = "函式庫詳情",
            DevTeamPrefix = "開發團隊：",
            RulesetPrefix = "規則庫：",
            NoDescFallback = "暫無詳細說明（來自離線規則庫）。",
            MatchedItemsTitle = "本包命中項目",
            ContributorsPrefix = "規則貢獻者：",
            OpenWebsite = "開啟專案官網",
            CopyLink = "複製連結",
            Copied = "已複製 ✓",
            Close = "關閉",
            TooltipDetail = "點擊檢視詳情",
            AssocTitle = "檔案關聯設定 · AppLook",
            AssocHint = "勾選雙擊時以 AppLook 預覽的格式（僅影響目前使用者，無需管理員權限）：",
            AssocMobileOnly = "僅選行動包",
            AssocSelectAll = "全選",
            AssocSelectNone = "全不選",
            AssocApply = "套用",
            AssocNoExe = "無法定位 QuickLook.exe 路徑，更新失敗。",
            AssocProgDesc = "AppLook 應用安裝包",
            AssocUpdatedOk = "✓ 已更新檔案關聯！",
            AssocUpdateFailedPrefix = "更新失敗："
        };

        private static UiStrings Ja() => new UiStrings
        {
            PreferZhDesc = false,
            BtnFileAssoc = "ファイル関連付け…",
            BtnAbout = "概要",
            AboutTitle = "AppLook について",
            AboutSubtitle = "アプリ・ゲームパッケージ向けクイックプレビューツール",
            AboutOpenGitHub = "GitHub を開く",
            Version = "バージョン",
            Size = "サイズ",
            MinOs = "最小 OS",
            TargetOs = "ターゲット OS",
            CompileSdk = "コンパイル SDK",
            Publisher = "発行元 / チーム",
            ExtensionType = "拡張ポイント",
            Page16kb = "16KB 整列",
            DexFiles = "DEX 数",
            DetectedRulesTitle = "検出されたフレームワーク / SDK",
            ClickRuleHint = "項目をクリックして詳細を表示",
            Description = "概要",
            MachoTitle = "Mach-O バイナリ解析",
            Executable = "実行ファイル",
            ArchSlices = "アーキテクチャ",
            Encryption = "FairPlay 暗号化",
            FairPlayEncrypted = "暗号化済み (App Store)",
            Decrypted = "未暗号化 / 復号済み",
            PieEnabled = "有効 ✓",
            PieDisabled = "無効 ⚠",
            Runtime = "ランタイム",
            LinkedDylibs = "動的リンクライブラリ",
            NativeLibsAndroid = "ネイティブライブラリ",
            NativeLibsApple = "内蔵 Frameworks & Dylibs",
            UnitLibs = "個",
            UnitArchs = "アーキテクチャ",
            UnitGroups = "種類",
            TotalPrefix = "合計",
            SwitchToPrefix = "切替:",
            AndroidComponentsTitle = "Android コンポーネントとマニフェスト",
            ComponentCounts = "コンポーネント数",
            ManifestFlags = "マニフェストフラグ",
            ComponentsDetail = "コンポーネント一覧",
            EmbeddedExtTitle = "内蔵拡張 / Watch",
            PrivacyManifestTitle = "iOS プライバシーマニフェスト",
            TrackingTrue = "true（トラッキングあり）",
            TrackingDomains = "トラッキングドメイン",
            CollectedData = "収集データ",
            UrlSchemesTitle = "URL スキームとバックグラウンド",
            BackgroundModes = "バックグラウンド",
            QuerySchemes = "クエリ許可リスト",
            AabModules = "AAB モジュール",
            SplitApks = "内蔵分割パッケージ",
            CertificatesTitle = "署名証明書",
            CertSubject = "サブジェクト",
            CertIssuer = "発行者",
            CertValidity = "有効期間",
            ExtraFields = "追加プロパティ",
            FeaturesRequired = "必須機能",
            FeaturesOptional = "任意機能",
            PermissionsTitle = "権限一覧",
            FileInfoTitle = "ファイル情報",
            PackageType = "形式",
            FileName = "ファイル名",
            FileSize = "サイズ",
            ModifiedAt = "更新日時",
            SupportedLocales = "対応言語",
            LocalesTotal = "言語",
            DetailWindowSuffix = "ライブラリ詳細",
            DevTeamPrefix = "開発元: ",
            RulesetPrefix = "ルール: ",
            NoDescFallback = "オフライン LibChecker-Rules から一致しましたが、説明は未登録です。",
            MatchedItemsTitle = "このパッケージでの一致項目",
            ContributorsPrefix = "貢献者: ",
            OpenWebsite = "公式サイトを開く",
            CopyLink = "リンクをコピー",
            Copied = "コピー済み ✓",
            Close = "閉じる",
            TooltipDetail = "クリックして詳細を表示",
            AssocTitle = "Windows ファイル関連付け · AppLook",
            AssocHint = "ダブルクリックで QuickLook + AppLook を起動する形式を選択してください（管理者権限不要）:",
            AssocMobileOnly = "モバイルのみ",
            AssocSelectAll = "すべて選択",
            AssocSelectNone = "すべて解除",
            AssocApply = "適用",
            AssocNoExe = "QuickLook.exe が見つからないため更新できません。",
            AssocProgDesc = "AppLook アプリパッケージ",
            AssocUpdatedOk = "✓ ファイル関連付けを更新しました！",
            AssocUpdateFailedPrefix = "更新失敗: "
        };

        private static UiStrings Ko() => new UiStrings
        {
            PreferZhDesc = false,
            BtnFileAssoc = "파일 연결 설정…",
            BtnAbout = "정보",
            AboutTitle = "AppLook 정보",
            AboutSubtitle = "앱 및 게임 패키지 빠른 미리보기 도구",
            AboutOpenGitHub = "GitHub 열기",
            Version = "버전",
            Size = "크기",
            MinOs = "최소 OS",
            TargetOs = "대상 OS",
            CompileSdk = "컴파일 SDK",
            Publisher = "게시자 / 팀",
            ExtensionType = "확장 지점",
            Page16kb = "16KB 정렬",
            DexFiles = "DEX 수",
            DetectedRulesTitle = "감지된 프레임워크 / SDK",
            ClickRuleHint = "항목을 클릭해 상세 정보 보기",
            Description = "설명",
            MachoTitle = "Mach-O 바이너리 분석",
            Executable = "실행 파일",
            ArchSlices = "아키텍처",
            Encryption = "FairPlay 암호화",
            FairPlayEncrypted = "암호화됨 (App Store)",
            Decrypted = "미암호화 / 복호화됨",
            PieEnabled = "활성화됨 ✓",
            PieDisabled = "비활성화됨 ⚠",
            Runtime = "런타임",
            LinkedDylibs = "동적 라이브러리",
            NativeLibsAndroid = "네이티브 라이브러리",
            NativeLibsApple = "내장 Frameworks & Dylibs",
            UnitLibs = "개",
            UnitArchs = "아키텍처",
            UnitGroups = "유형",
            TotalPrefix = "총",
            SwitchToPrefix = "전환:",
            AndroidComponentsTitle = "Android 컴포넌트 및 매니페스트",
            ComponentCounts = "컴포넌트 수",
            ManifestFlags = "매니페스트 플래그",
            ComponentsDetail = "컴포넌트 상세",
            EmbeddedExtTitle = "내장 확장 / Watch",
            PrivacyManifestTitle = "iOS 개인정보 매니페스트",
            TrackingTrue = "true (추적 선언됨)",
            TrackingDomains = "추적 도메인",
            CollectedData = "수집 데이터",
            UrlSchemesTitle = "URL 스킴 및 백그라운드",
            BackgroundModes = "백그라운드 모드",
            QuerySchemes = "조회 스킴",
            AabModules = "AAB 모듈",
            SplitApks = "내장 분할 패키지",
            CertificatesTitle = "서명 인증서",
            CertSubject = "주체",
            CertIssuer = "발급자",
            CertValidity = "유효 기간",
            ExtraFields = "추가 속성",
            FeaturesRequired = "필수 기능",
            FeaturesOptional = "선택 기능",
            PermissionsTitle = "권한 목록",
            FileInfoTitle = "파일 정보",
            PackageType = "유형",
            FileName = "파일 이름",
            FileSize = "크기",
            ModifiedAt = "수정 시각",
            SupportedLocales = "지원 언어",
            LocalesTotal = "개 언어",
            DetailWindowSuffix = "라이브러리 상세",
            DevTeamPrefix = "개발팀: ",
            RulesetPrefix = "규칙셋: ",
            NoDescFallback = "오프라인 LibChecker-Rules에서 일치했으나 상세 설명이 없습니다.",
            MatchedItemsTitle = "이 패키지에서 일치한 항목",
            ContributorsPrefix = "기여자: ",
            OpenWebsite = "프로젝트 웹사이트 열기",
            CopyLink = "링크 복사",
            Copied = "복사됨 ✓",
            Close = "닫기",
            TooltipDetail = "클릭하여 상세 보기",
            AssocTitle = "Windows 파일 연결 설정 · AppLook",
            AssocHint = "더블클릭 시 QuickLook + AppLook으로 열 형식을 선택하세요 (관리자 권한 불필요):",
            AssocMobileOnly = "모바일만",
            AssocSelectAll = "전체 선택",
            AssocSelectNone = "전체 해제",
            AssocApply = "적용",
            AssocNoExe = "QuickLook.exe 경로를 찾을 수 없어 업데이트에 실패했습니다.",
            AssocProgDesc = "AppLook 앱 패키지",
            AssocUpdatedOk = "✓ Windows 파일 연결이 업데이트되었습니다!",
            AssocUpdateFailedPrefix = "업데이트 실패: "
        };

        private static UiStrings En() => new UiStrings
        {
            PreferZhDesc = false,
            BtnFileAssoc = "File Associations…",
            BtnAbout = "About",
            AboutTitle = "About AppLook",
            AboutSubtitle = "Instant preview & inspector for app and game packages",
            AboutOpenGitHub = "Open GitHub",
            Version = "Version",
            Size = "Size",
            MinOs = "Minimum OS",
            TargetOs = "Target OS",
            CompileSdk = "Compile SDK",
            Publisher = "Publisher / Team",
            ExtensionType = "Extension Point",
            Page16kb = "16KB Alignment",
            DexFiles = "DEX Files",
            DetectedRulesTitle = "Detected Frameworks / SDKs",
            ClickRuleHint = "Click an item for library details",
            Description = "Description",
            MachoTitle = "Mach-O Binary Analysis",
            Executable = "Executable",
            ArchSlices = "Architectures",
            Encryption = "FairPlay Encryption",
            FairPlayEncrypted = "Encrypted (App Store)",
            Decrypted = "Unencrypted / Decrypted",
            PieEnabled = "Enabled ✓",
            PieDisabled = "Disabled ⚠",
            Runtime = "Runtime",
            LinkedDylibs = "Linked Dynamic Libraries",
            NativeLibsAndroid = "Native Libraries",
            NativeLibsApple = "Embedded Frameworks & Dylibs",
            UnitLibs = "libs",
            UnitArchs = "ABIs",
            UnitGroups = "groups",
            TotalPrefix = "Total",
            SwitchToPrefix = "Switch to",
            AndroidComponentsTitle = "Android Components & Manifest Flags",
            ComponentCounts = "Components",
            ManifestFlags = "Manifest Flags",
            ComponentsDetail = "Components Detail",
            EmbeddedExtTitle = "Embedded Extensions / Watch",
            PrivacyManifestTitle = "iOS Privacy Manifest",
            TrackingTrue = "true (Cross-app tracking)",
            TrackingDomains = "Tracking Domains",
            CollectedData = "Collected Data Types",
            UrlSchemesTitle = "URL Schemes & Background Modes",
            BackgroundModes = "Background Modes",
            QuerySchemes = "Query Schemes",
            AabModules = "AAB Modules",
            SplitApks = "Embedded Split Packages",
            CertificatesTitle = "Signing Certificates",
            CertSubject = "Subject",
            CertIssuer = "Issuer",
            CertValidity = "Validity",
            ExtraFields = "Additional Properties",
            FeaturesRequired = "Required Features",
            FeaturesOptional = "Optional Features",
            PermissionsTitle = "Permissions",
            FileInfoTitle = "File Information",
            PackageType = "Package Type",
            FileName = "File Name",
            FileSize = "File Size",
            ModifiedAt = "Modified",
            SupportedLocales = "Locales",
            LocalesTotal = "locales total",
            DetailWindowSuffix = "Library Details",
            DevTeamPrefix = "Developer: ",
            RulesetPrefix = "Ruleset: ",
            NoDescFallback = "Matched from offline LibChecker-Rules; no detailed description is available upstream.",
            MatchedItemsTitle = "Matched in This Package",
            ContributorsPrefix = "Rule contributors: ",
            OpenWebsite = "Open Website",
            CopyLink = "Copy Link",
            Copied = "Copied ✓",
            Close = "Close",
            TooltipDetail = "Click to view details",
            AssocTitle = "Windows File Associations · AppLook",
            AssocHint = "Select formats to open with QuickLook + AppLook on double-click (HKCU only, no admin required):",
            AssocMobileOnly = "Mobile Only",
            AssocSelectAll = "Select All",
            AssocSelectNone = "Clear All",
            AssocApply = "Apply",
            AssocNoExe = "Unable to locate QuickLook.exe; update failed.",
            AssocProgDesc = "AppLook Application Package",
            AssocUpdatedOk = "✓ Windows file associations updated for current user!",
            AssocUpdateFailedPrefix = "Update failed: "
        };
    }
}
