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
        }
    }

    /// 返回所属平台分类
    pub fn platform(self) -> &'static str {
        match self {
            Self::Apk | Self::Aab | Self::Apkm | Self::Apks | Self::Xapk => "Android",
            Self::Ipa | Self::Tipa | Self::XcArchive | Self::AppEx | Self::MobileProvision => {
                "Apple"
            }
            Self::Hap => "HarmonyOS",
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpireStatus {
    Valid,
    Expiring,
    Expired,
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

impl Default for ExpireStatus {
    fn default() -> Self {
        Self::Unknown
    }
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
    /// 原始 PNG 字节（序列化跳过，供缩略图与内部使用）
    #[serde(skip)]
    pub icon_png_bytes: Option<Vec<u8>>,

    // Android 专有字段
    pub permissions: Vec<String>,
    pub features_required: Vec<String>,
    pub features_optional: Vec<String>,
    pub launch_activity: Option<String>,
    pub activities_count: usize,
    pub services_count: usize,
    pub receivers_count: usize,
    pub providers_count: usize,
    pub debuggable: Option<bool>,
    pub signature_schemes: Vec<String>,
    pub split_modules: Vec<String>,
    pub split_apks: Vec<String>,

    // Apple 专有字段（对标 QLAppBundle）
    pub archive_comment: Option<String>,
    pub itunes_metadata: Option<ItunesMetadata>,
    pub transport_security: Vec<KeyValue>,
    pub entitlements: Vec<KeyValue>,
    pub provisioning: Option<ProvisioningInfo>,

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
            icon_png_bytes: None,
            permissions: Vec::new(),
            features_required: Vec::new(),
            features_optional: Vec::new(),
            launch_activity: None,
            activities_count: 0,
            services_count: 0,
            receivers_count: 0,
            providers_count: 0,
            debuggable: None,
            signature_schemes: Vec::new(),
            split_modules: Vec::new(),
            split_apks: Vec::new(),
            archive_comment: None,
            itunes_metadata: None,
            transport_security: Vec::new(),
            entitlements: Vec::new(),
            provisioning: None,
            certificates: Vec::new(),
            extra_fields: Vec::new(),
            warnings: Vec::new(),
        }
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
