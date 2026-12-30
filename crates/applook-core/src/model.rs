use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// 支持的应用包格式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageKind {
    Apk,
    Aab,
    Apkm,
    Apks,
    Xapk,
    Ipa,
    Tipa,
    XcArchive,
    AppEx,
    MobileProvision,
    Hap,
    Msix,
    Appx,
    MsixBundle,
    AppxBundle,
    Nupkg,
    Hsp,
    HarmonyApp,
    Aar,
    Deb,
    Pkg,
    Ps5Pkg,
    Ps4Pkg,
    Ps3Pkg,
    Ps5Exfat,
    Ps5Ffpfsc,
    Ps5Folder,
    Ps3Folder,
    Ps3Iso,
    Ps2Iso,
    SwitchNsp,
    SwitchXci,
    WiiuFolder,
    Xbox360Pkg,
    Xbox360Iso,
}

impl PackageKind {
    /// 返回面向界面展示的格式名称
    pub fn display_label(self) -> &'static str {
        match self {
            Self::Apk => "Android Package (APK)",
            Self::Aab => "Android App Bundle (AAB)",
            Self::Apkm => "Android Split Bundle (APKM)",
            Self::Apks => "Android Split APKs (APKS)",
            Self::Xapk => "Android XAPK Bundle",
            Self::Ipa => "iOS App Package (IPA)",
            Self::Tipa => "TrollStore iOS App (TIPA)",
            Self::XcArchive => "Xcode Archive (.xcarchive)",
            Self::AppEx => "Apple App Extension (.appex)",
            Self::MobileProvision => "Apple Provisioning Profile",
            Self::Hap => "HarmonyOS Ability Package (HAP)",
            Self::Msix => "Windows App Package (MSIX)",
            Self::Appx => "Windows App Package (APPX)",
            Self::MsixBundle => "Windows App Bundle (MSIXBUNDLE)",
            Self::AppxBundle => "Windows App Bundle (APPXBUNDLE)",
            Self::Nupkg => "NuGet Package (.nupkg)",
            Self::Hsp => "HarmonyOS Shared Package (HSP)",
            Self::HarmonyApp => "HarmonyOS App Bundle (.app)",
            Self::Aar => "Android Library (AAR)",
            Self::Deb => "Debian / iOS Tweak Package (DEB)",
            Self::Pkg => "macOS Installer Package (PKG)",
            Self::Ps5Pkg => "PlayStation 5 Package (PKG)",
            Self::Ps4Pkg => "PlayStation 4 Package (PKG)",
            Self::Ps3Pkg => "PlayStation 3 Package (PKG)",
            Self::Ps5Exfat => "PlayStation 5 exFAT Game Image",
            Self::Ps5Ffpfsc => "PlayStation 5 Compressed PFS Image (.ffpfsc)",
            Self::Ps5Folder => "PlayStation 5 Extracted Game Folder",
            Self::Ps3Folder => "PlayStation 3 Game Folder",
            Self::Ps3Iso => "PlayStation 3 Disc Image (ISO)",
            Self::Ps2Iso => "PlayStation 2 Disc Image (ISO)",
            Self::SwitchNsp => "Nintendo Switch Package (NSP)",
            Self::SwitchXci => "Nintendo Switch Gamecard (XCI)",
            Self::WiiuFolder => "Nintendo Wii U NUS Folder",
            Self::Xbox360Pkg => "Xbox 360 Package (STFS / XEX / GOD)",
            Self::Xbox360Iso => "Xbox 360 Disc Image (XDVDFS ISO)",
        }
    }

    /// 返回所属平台分类
    pub fn platform(self) -> &'static str {
        match self {
            Self::Apk | Self::Aab | Self::Apkm | Self::Apks | Self::Xapk => "Android",
            Self::Ipa | Self::Tipa | Self::XcArchive | Self::AppEx | Self::MobileProvision => {
                "Apple"
            }
            Self::Hap | Self::Hsp | Self::HarmonyApp => "HarmonyOS",
            Self::Aar => "Android",
            Self::Deb => "Apple",
            Self::Pkg => "Apple",
            Self::Ps5Pkg
            | Self::Ps4Pkg
            | Self::Ps3Pkg
            | Self::Ps5Exfat
            | Self::Ps5Ffpfsc
            | Self::Ps5Folder
            | Self::Ps3Folder
            | Self::Ps3Iso
            | Self::Ps2Iso => "PlayStation",
            Self::SwitchNsp | Self::SwitchXci | Self::WiiuFolder => "Switch",
            Self::Xbox360Pkg | Self::Xbox360Iso => "Xbox",
            Self::Msix | Self::Appx | Self::MsixBundle | Self::AppxBundle => "Windows",
            Self::Nupkg => "Package",
        }
    }

    /// 短徽章文本
    pub fn badge(self) -> &'static str {
        match self {
            Self::Apk => "APK",
            Self::Aab => "AAB",
            Self::Apkm => "APKM",
            Self::Apks => "APKS",
            Self::Xapk => "XAPK",
            Self::Ipa => "IPA",
            Self::Tipa => "TIPA",
            Self::XcArchive => "XCARCHIVE",
            Self::AppEx => "APPEX",
            Self::MobileProvision => "PROVISION",
            Self::Hap => "HAP",
            Self::Msix => "MSIX",
            Self::Appx => "APPX",
            Self::MsixBundle => "MSIXBUNDLE",
            Self::AppxBundle => "APPXBUNDLE",
            Self::Nupkg => "NUPKG",
            Self::Hsp => "HSP",
            Self::HarmonyApp => "APP",
            Self::Aar => "AAR",
            Self::Deb => "DEB",
            Self::Pkg => "PKG",
            Self::Ps5Pkg => "PS5",
            Self::Ps4Pkg => "PS4",
            Self::Ps3Pkg => "PS3",
            Self::Ps5Exfat => "EXFAT",
            Self::Ps5Ffpfsc => "PFSC",
            Self::Ps5Folder => "PS5",
            Self::Ps3Folder => "PS3",
            Self::Ps3Iso => "PS3",
            Self::Ps2Iso => "PS2",
            Self::SwitchNsp => "NSP",
            Self::SwitchXci => "XCI",
            Self::WiiuFolder => "WIIU",
            Self::Xbox360Pkg => "X360",
            Self::Xbox360Iso => "X360",
        }
    }
}

/// 通用键值条目（用于 Entitlements、ATS、扩展字段）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeyValue {
    pub key: String,
    pub value: String,
}

/// 证书/配置文件有效状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpireStatus {
    Valid,
    Expiring,
    Expired,
    #[default]
    Unknown,
}

/// 签名证书摘要信息（兼容 Android APK X.509 与 Apple DeveloperCertificates）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CertificateInfo {
    pub subject: String,
    pub issuer: Option<String>,
    pub organization: Option<String>,
    pub serial: Option<String>,
    pub not_before: Option<String>,
    pub not_after: Option<String>,
    pub expire_status: Option<ExpireStatus>,
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
    /// 证书来源签名方案（v1 / v2 / v3 / v3.1）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
}

/// 包体积构成分段（按压缩后占用统计）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SizeSegment {
    /// 稳定分类键：dex / native / resources / assets / frameworks / plugins / binary / other
    pub key: String,
    pub label: String,
    pub bytes: u64,
    pub bytes_human: String,
    pub percent: f32,
}

/// 权限风险等级与说明（支持 Android / HarmonyOS / Apple 敏感权限分级）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PermissionInfo {
    pub name: String,
    /// 风险等级："high" | "medium" | "normal"
    pub risk: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desc_zh: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desc_en: Option<String>,
}

/// iOS iTunesMetadata.plist 信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ItunesMetadata {
    pub item_id: Option<String>,
    pub item_name: Option<String>,
    pub artist_name: Option<String>,
    pub genre: Option<String>,
    pub release_date: Option<String>,
    pub apple_id: Option<String>,
    pub purchase_date: Option<String>,
    pub price: Option<String>,
}

/// Apple Provisioning Profile 信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProvisioningInfo {
    pub profile_name: Option<String>,
    pub uuid: Option<String>,
    pub profile_type: Option<String>,
    pub platforms: Vec<String>,
    pub team_name: Option<String>,
    pub team_ids: Vec<String>,
    pub app_id_name: Option<String>,
    pub creation_date: Option<String>,
    pub expiration_date: Option<String>,
    pub expire_status: ExpireStatus,
    pub provisioned_devices: Vec<String>,
    pub provisions_all_devices: bool,
}

/// 规则匹配识别出的框架 / SDK / 加固特征（参考 LibChecker-Rules）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DetectedRule {
    pub name: String,
    pub category: String, // Framework / SDK / Packer / Engine / Push / Analytics / Security
    pub source: String,   // 命中的库名、组件名或文件路径
    /// 关联的规则详情 ID（可在 PackageInfo.rule_details 中查询完整中英文介绍与官网）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
}

/// 库 / SDK 规则详情（供预览界面点击弹窗展示，来源为离线 LibChecker-Rules 与内置扩展知识库）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleDetail {
    pub id: String,
    pub label: String,
    pub category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev_team: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_zh: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_link: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contributors: Vec<String>,
    pub rule_source: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub matched_sources: Vec<String>,
}

/// 原生动态库条目（Android .so 或 iOS Embedded Framework / .dylib）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NativeLibInfo {
    pub name: String,
    pub abi: String,
    pub size: u64,
    pub size_human: String,
    /// ELF 位宽或 Mach-O 架构描述（如 ELF64 AArch64 / Framework）
    pub format_info: Option<String>,
    /// Android 15+ 16KB 页对齐状态（Some(true)=16KB兼容, Some(false)=仅4KB/未对齐, None=不适用）
    pub page_16kb_aligned: Option<bool>,
    /// ZIP 存储方式与偏移对齐备注（如 STORED 16KB / DEFLATED）
    pub alignment_note: Option<String>,
    /// 命中的 SDK 规则标签
    pub rule_label: Option<String>,
    pub rule_category: Option<String>,
    /// 关联的规则详情 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
}

/// Android 组件明细（Activity / Service / Receiver / Provider）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComponentInfo {
    pub name: String,
    pub kind: String, // activity / service / receiver / provider
    pub exported: Option<bool>,
    pub rule_label: Option<String>,
    /// 关联的规则详情 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
}

/// iOS Mach-O 主二进制静态安全体检结果（参考 BinaryExplorer / IPAAuditor）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MachoAnalysis {
    pub executable_name: String,
    pub architectures: Vec<String>,
    /// FairPlay 加密标志（Some(true)=App Store 加密, Some(false)=已砸壳/未加密）
    pub encrypted: Option<bool>,
    pub pie: Option<bool>,
    pub uses_swift: bool,
    pub uses_objc: bool,
    pub min_os_from_binary: Option<String>,
    pub sdk_from_binary: Option<String>,
    pub linked_dylibs: Vec<String>,
    pub rpaths: Vec<String>,
}

/// iOS 内嵌扩展 (.appex) 或 Watch 应用信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EmbeddedExtensionInfo {
    pub name: String,
    pub bundle_id: Option<String>,
    pub extension_point: Option<String>,
    pub version: Option<String>,
}

/// iOS 17+ PrivacyInfo.xcprivacy 隐私清单体检结果
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PrivacyManifestInfo {
    pub files_found: Vec<String>,
    pub tracking_enabled: Option<bool>,
    pub tracking_domains: Vec<String>,
    pub accessed_api_types: Vec<String>,
    pub collected_data_types: Vec<String>,
}

/// 游戏包内文件条目（供 Files Tab 目录树展示）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameEntryInfo {
    pub path: String,
    pub size: u64,
    pub size_human: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// 容器内部条目 ID（例如 PS4/PS5 CNT Entry ID: 0x1200）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<u32>,
    /// 条目在包体内的绝对字节偏移（供随机寻址预览与单文件提取）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 是否属于容器内部系统元数据条目（Files Tab 可默认折叠归类）
    #[serde(default)]
    pub is_system: bool,
}

/// 游戏包内嵌媒体图片（icon0 / pic0 / pic1 / pic2 等，供 Images Tab 画廊展示）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameMediaImage {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub png_base64: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_human: Option<String>,
}

/// PlayStation 奖杯条目（来自 trophy00.ucp 或 trophy00.trp）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrophyItem {
    pub id: String,
    /// 等级：Platinum / Gold / Silver / Bronze
    pub grade: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_name: Option<String>,
}

/// PlayStation 奖杯集合汇总
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrophySummary {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub np_comm_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    pub total: usize,
    pub platinum: usize,
    pub gold: usize,
    pub silver: usize,
    pub bronze: usize,
    #[serde(default)]
    pub icon_count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_icon_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_language: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<KeyValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<TrophyItem>,
}

/// 主机游戏包专属结构化元信息（参考 Loopayeh/pkg-viewer：PS3/PS4/PS5/Switch/Xbox360 统一模型）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GamePackageInfo {
    pub console: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concept_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region_short: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distribution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_official: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_firmware: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drm_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pfs_image_summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_count: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_count: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_png_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media_images: Vec<GameMediaImage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<GameEntryInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trophies: Option<TrophySummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raw_params: Vec<KeyValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_filename: Option<String>,
}

/// 跨平台统一的应用包解析结果模型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageInfo {
    pub kind: PackageKind,
    pub kind_label: String,
    pub badge: String,
    pub platform: String,

    pub file_name: String,
    pub file_path: String,
    pub file_size: u64,
    pub file_size_human: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_sha256: Option<String>,
    pub modified_at: Option<String>,

    pub app_name: Option<String>,
    pub package_id: Option<String>,
    pub version_name: Option<String>,
    pub version_code: Option<String>,
    pub extension_type: Option<String>,
    pub publisher: Option<String>,
    pub description: Option<String>,

    pub min_os: Option<String>,
    pub target_os: Option<String>,
    pub compile_sdk: Option<String>,
    pub architectures: Vec<String>,
    pub device_families: Vec<String>,
    pub supported_locales: Vec<String>,

    /// 归一化为标准 PNG 后的 Base64 字符串（供 HTML 与 JSON 客户端渲染）
    pub icon_png_base64: Option<String>,
    /// 纯矢量图标的 SVG 文本（当应用仅提供 Android `<vector>` 图标时用于无损高清预览）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_svg: Option<String>,
    /// 原始 PNG 字节（序列化跳过，供缩略图与内部使用）
    #[serde(skip)]
    pub icon_png_bytes: Option<Vec<u8>>,

    // 深度体检通用字段（对标 LibChecker & BinaryExplorer）
    /// 技术特性徽标（如 Kotlin、Compose、Flutter、Pure 64-bit、16KB Aligned、PIE、Decrypted）
    pub tech_tags: Vec<String>,
    /// 识别出的第三方 SDK / 框架 / 加固壳清单
    pub detected_rules: Vec<DetectedRule>,
    /// 本包命中的库规则详情字典（rule_id -> RuleDetail，供前端点击弹窗展示）
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rule_details: BTreeMap<String, RuleDetail>,
    /// 离线规则库版本信息（如 "LibChecker-Rules v51"）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules_version: Option<String>,
    /// 原生动态库（Android .so 或 iOS Frameworks/*.dylib）明细
    pub native_libs: Vec<NativeLibInfo>,

    // Android 专有字段
    pub permissions: Vec<String>,
    /// 带风险等级与中英说明的结构化权限明细（Android / HarmonyOS / Apple 通用）
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permission_details: Vec<PermissionInfo>,
    pub features_required: Vec<String>,
    pub features_optional: Vec<String>,
    pub launch_activity: Option<String>,
    pub activities_count: usize,
    pub services_count: usize,
    pub receivers_count: usize,
    pub providers_count: usize,
    pub components: Vec<ComponentInfo>,
    pub dex_count: usize,
    pub agp_version: Option<String>,
    pub page_16kb_summary: Option<String>,
    pub debuggable: Option<bool>,
    pub allow_backup: Option<bool>,
    pub uses_cleartext_traffic: Option<bool>,
    pub extract_native_libs: Option<bool>,
    pub signature_schemes: Vec<String>,
    pub split_modules: Vec<String>,
    pub split_apks: Vec<String>,
    /// 包体积构成（DEX / 原生库 / 资源 / Assets 等占比）
    #[serde(default)]
    pub size_breakdown: Vec<SizeSegment>,

    // Apple 专有字段（对标 QLAppBundle + BinaryExplorer + IPAAuditor）
    pub archive_comment: Option<String>,
    pub itunes_metadata: Option<ItunesMetadata>,
    pub transport_security: Vec<KeyValue>,
    pub entitlements: Vec<KeyValue>,
    pub provisioning: Option<ProvisioningInfo>,
    pub macho: Option<MachoAnalysis>,
    pub embedded_extensions: Vec<EmbeddedExtensionInfo>,
    pub privacy_manifest: Option<PrivacyManifestInfo>,
    pub url_schemes: Vec<String>,
    pub query_schemes: Vec<String>,
    pub background_modes: Vec<String>,

    // 主机游戏包扩展模型（PS3/PS4/PS5/Switch/Xbox360）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<GamePackageInfo>,

    // 通用签名证书与扩展字段
    pub certificates: Vec<CertificateInfo>,
    pub extra_fields: Vec<KeyValue>,
    pub warnings: Vec<String>,
}

impl PackageInfo {
    /// 创建一个带有基础文件元信息的空模型
    pub fn new(kind: PackageKind, file_name: String, file_path: String, file_size: u64) -> Self {
        Self {
            kind,
            kind_label: kind.display_label().to_string(),
            badge: kind.badge().to_string(),
            platform: kind.platform().to_string(),
            file_name,
            file_path,
            file_size,
            file_size_human: format_bytes(file_size),
            file_sha256: None,
            modified_at: None,
            app_name: None,
            package_id: None,
            version_name: None,
            version_code: None,
            extension_type: None,
            publisher: None,
            description: None,
            min_os: None,
            target_os: None,
            compile_sdk: None,
            architectures: Vec::new(),
            device_families: Vec::new(),
            supported_locales: Vec::new(),
            icon_png_base64: None,
            icon_svg: None,
            icon_png_bytes: None,
            tech_tags: Vec::new(),
            detected_rules: Vec::new(),
            rule_details: BTreeMap::new(),
            rules_version: None,
            native_libs: Vec::new(),
            permissions: Vec::new(),
            permission_details: Vec::new(),
            features_required: Vec::new(),
            features_optional: Vec::new(),
            launch_activity: None,
            activities_count: 0,
            services_count: 0,
            receivers_count: 0,
            providers_count: 0,
            components: Vec::new(),
            dex_count: 0,
            agp_version: None,
            page_16kb_summary: None,
            debuggable: None,
            allow_backup: None,
            uses_cleartext_traffic: None,
            extract_native_libs: None,
            signature_schemes: Vec::new(),
            split_modules: Vec::new(),
            split_apks: Vec::new(),
            size_breakdown: Vec::new(),
            archive_comment: None,
            itunes_metadata: None,
            transport_security: Vec::new(),
            entitlements: Vec::new(),
            provisioning: None,
            macho: None,
            embedded_extensions: Vec::new(),
            privacy_manifest: None,
            url_schemes: Vec::new(),
            query_schemes: Vec::new(),
            background_modes: Vec::new(),
            game: None,
            certificates: Vec::new(),
            extra_fields: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// 去重追加技术特性标签
    pub fn push_tech_tag(&mut self, tag: impl Into<String>) {
        let t = tag.into();
        if !self.tech_tags.iter().any(|x| x == &t) {
            self.tech_tags.push(t);
        }
    }

    /// 去重追加识别出的 SDK / 框架 / 加固规则（基础版，不带详情字典）
    pub fn push_detected_rule(&mut self, name: &str, category: &str, source: &str) {
        if !self
            .detected_rules
            .iter()
            .any(|r| r.name == name && r.category == category)
        {
            self.detected_rules.push(DetectedRule {
                name: name.to_string(),
                category: category.to_string(),
                source: source.to_string(),
                rule_id: None,
            });
        }
    }

    /// 记录带完整详情的规则命中（自动写入 rule_details 字典并合并 matched_sources）
    pub fn push_rule_detail(&mut self, detail: RuleDetail, matched_source: &str) -> String {
        let id = detail.id.clone();
        let name = detail.label.clone();
        let category = detail.category.clone();

        let entry = self.rule_details.entry(id.clone()).or_insert_with(|| {
            let mut d = detail;
            d.matched_sources.clear();
            d
        });
        if !matched_source.is_empty()
            && !entry.matched_sources.iter().any(|s| s == matched_source)
            && entry.matched_sources.len() < 32
        {
            entry.matched_sources.push(matched_source.to_string());
        }

        if let Some(existing) = self.detected_rules.iter_mut().find(|r| {
            r.rule_id.as_deref() == Some(id.as_str())
                || (r.name == name && r.category == category)
        }) {
            if existing.rule_id.is_none() {
                existing.rule_id = Some(id.clone());
            }
        } else {
            self.detected_rules.push(DetectedRule {
                name,
                category,
                source: matched_source.to_string(),
                rule_id: Some(id.clone()),
            });
        }
        id
    }
}

/// 人类可读文件大小格式化
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}
