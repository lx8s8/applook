using System.Collections.Generic;
using System.Runtime.Serialization;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// 与 applook-core JSON 契约一一对应的反序列化模型（零第三方 JSON 库依赖）
    /// </summary>
    [DataContract]
    public sealed class KeyValueItem
    {
        [DataMember(Name = "key")] public string Key { get; set; }
        [DataMember(Name = "value")] public string Value { get; set; }
    }

    [DataContract]
    public sealed class DetectedRule
    {
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "category")] public string Category { get; set; }
        [DataMember(Name = "source")] public string Source { get; set; }
        [DataMember(Name = "rule_id")] public string RuleId { get; set; }
    }

    [DataContract]
    public sealed class RuleDetail
    {
        [DataMember(Name = "id")] public string Id { get; set; }
        [DataMember(Name = "label")] public string Label { get; set; }
        [DataMember(Name = "category")] public string Category { get; set; }
        [DataMember(Name = "dev_team")] public string DevTeam { get; set; }
        [DataMember(Name = "description_zh")] public string DescriptionZh { get; set; }
        [DataMember(Name = "description_en")] public string DescriptionEn { get; set; }
        [DataMember(Name = "source_link")] public string SourceLink { get; set; }
        [DataMember(Name = "contributors")] public List<string> Contributors { get; set; }
        [DataMember(Name = "rule_source")] public string RuleSource { get; set; }
        [DataMember(Name = "matched_sources")] public List<string> MatchedSources { get; set; }
    }

    [DataContract]
    public sealed class NativeLibInfo
    {
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "abi")] public string Abi { get; set; }
        [DataMember(Name = "size")] public long Size { get; set; }
        [DataMember(Name = "size_human")] public string SizeHuman { get; set; }
        [DataMember(Name = "format_info")] public string FormatInfo { get; set; }
        [DataMember(Name = "page_16kb_aligned")] public bool? Page16kbAligned { get; set; }
        [DataMember(Name = "alignment_note")] public string AlignmentNote { get; set; }
        [DataMember(Name = "rule_label")] public string RuleLabel { get; set; }
        [DataMember(Name = "rule_id")] public string RuleId { get; set; }
    }

    [DataContract]
    public sealed class ComponentInfo
    {
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "kind")] public string Kind { get; set; }
        [DataMember(Name = "exported")] public bool? Exported { get; set; }
        [DataMember(Name = "rule_label")] public string RuleLabel { get; set; }
        [DataMember(Name = "rule_id")] public string RuleId { get; set; }
    }

    [DataContract]
    public sealed class MachoAnalysis
    {
        [DataMember(Name = "executable_name")] public string ExecutableName { get; set; }
        [DataMember(Name = "architectures")] public List<string> Architectures { get; set; }
        [DataMember(Name = "encrypted")] public bool? Encrypted { get; set; }
        [DataMember(Name = "pie")] public bool? Pie { get; set; }
        [DataMember(Name = "uses_swift")] public bool UsesSwift { get; set; }
        [DataMember(Name = "uses_objc")] public bool UsesObjc { get; set; }
        [DataMember(Name = "linked_dylibs")] public List<string> LinkedDylibs { get; set; }
        [DataMember(Name = "rpaths")] public List<string> Rpaths { get; set; }
    }

    [DataContract]
    public sealed class EmbeddedExtensionInfo
    {
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "bundle_id")] public string BundleId { get; set; }
        [DataMember(Name = "extension_point")] public string ExtensionPoint { get; set; }
    }

    [DataContract]
    public sealed class PrivacyManifestInfo
    {
        [DataMember(Name = "files_found")] public List<string> FilesFound { get; set; }
        [DataMember(Name = "tracking_enabled")] public bool? TrackingEnabled { get; set; }
        [DataMember(Name = "tracking_domains")] public List<string> TrackingDomains { get; set; }
        [DataMember(Name = "accessed_api_types")] public List<string> AccessedApiTypes { get; set; }
        [DataMember(Name = "collected_data_types")] public List<string> CollectedDataTypes { get; set; }
    }

    [DataContract]
    public sealed class CertificateInfo
    {
        [DataMember(Name = "subject")] public string Subject { get; set; }
        [DataMember(Name = "issuer")] public string Issuer { get; set; }
        [DataMember(Name = "organization")] public string Organization { get; set; }
        [DataMember(Name = "serial")] public string Serial { get; set; }
        [DataMember(Name = "not_before")] public string NotBefore { get; set; }
        [DataMember(Name = "not_after")] public string NotAfter { get; set; }
        [DataMember(Name = "expire_status")] public string ExpireStatus { get; set; }
        [DataMember(Name = "sha256")] public string Sha256 { get; set; }
        [DataMember(Name = "sha1")] public string Sha1 { get; set; }
        [DataMember(Name = "md5")] public string Md5 { get; set; }
        [DataMember(Name = "scheme")] public string Scheme { get; set; }
    }

    [DataContract]
    public sealed class SizeSegment
    {
        [DataMember(Name = "key")] public string Key { get; set; }
        [DataMember(Name = "label")] public string Label { get; set; }
        [DataMember(Name = "bytes")] public long Bytes { get; set; }
        [DataMember(Name = "bytes_human")] public string BytesHuman { get; set; }
        [DataMember(Name = "percent")] public float Percent { get; set; }
    }

    [DataContract]
    public sealed class PermissionInfo
    {
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "risk")] public string Risk { get; set; }
        [DataMember(Name = "category")] public string Category { get; set; }
        [DataMember(Name = "desc_zh")] public string DescZh { get; set; }
        [DataMember(Name = "desc_en")] public string DescEn { get; set; }
    }

    [DataContract]
    public sealed class ItunesMetadata
    {
        [DataMember(Name = "item_id")] public string ItemId { get; set; }
        [DataMember(Name = "item_name")] public string ItemName { get; set; }
        [DataMember(Name = "artist_name")] public string ArtistName { get; set; }
        [DataMember(Name = "genre")] public string Genre { get; set; }
        [DataMember(Name = "release_date")] public string ReleaseDate { get; set; }
        [DataMember(Name = "apple_id")] public string AppleId { get; set; }
        [DataMember(Name = "purchase_date")] public string PurchaseDate { get; set; }
        [DataMember(Name = "price")] public string Price { get; set; }
    }

    [DataContract]
    public sealed class ProvisioningInfo
    {
        [DataMember(Name = "profile_name")] public string ProfileName { get; set; }
        [DataMember(Name = "uuid")] public string Uuid { get; set; }
        [DataMember(Name = "profile_type")] public string ProfileType { get; set; }
        [DataMember(Name = "platforms")] public List<string> Platforms { get; set; }
        [DataMember(Name = "team_name")] public string TeamName { get; set; }
        [DataMember(Name = "team_ids")] public List<string> TeamIds { get; set; }
        [DataMember(Name = "creation_date")] public string CreationDate { get; set; }
        [DataMember(Name = "expiration_date")] public string ExpirationDate { get; set; }
        [DataMember(Name = "expire_status")] public string ExpireStatus { get; set; }
        [DataMember(Name = "provisioned_devices")] public List<string> ProvisionedDevices { get; set; }
        [DataMember(Name = "provisions_all_devices")] public bool ProvisionsAllDevices { get; set; }
    }

    [DataContract]
    public sealed class GameEntryInfo
    {
        [DataMember(Name = "path")] public string Path { get; set; }
        [DataMember(Name = "size")] public long Size { get; set; }
        [DataMember(Name = "size_human")] public string SizeHuman { get; set; }
        [DataMember(Name = "codec")] public string Codec { get; set; }
        [DataMember(Name = "entry_id")] public uint? EntryId { get; set; }
        [DataMember(Name = "offset")] public long? Offset { get; set; }
        [DataMember(Name = "is_system")] public bool IsSystem { get; set; }
    }

    [DataContract]
    public sealed class GameMediaImage
    {
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "width")] public int Width { get; set; }
        [DataMember(Name = "height")] public int Height { get; set; }
        [DataMember(Name = "png_base64")] public string PngBase64 { get; set; }
        [DataMember(Name = "size")] public long? Size { get; set; }
        [DataMember(Name = "size_human")] public string SizeHuman { get; set; }
    }

    [DataContract]
    public sealed class TrophyItem
    {
        [DataMember(Name = "id")] public string Id { get; set; }
        [DataMember(Name = "grade")] public string Grade { get; set; }
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "detail")] public string Detail { get; set; }
        [DataMember(Name = "hidden")] public bool Hidden { get; set; }
        [DataMember(Name = "icon_base64")] public string IconBase64 { get; set; }
        [DataMember(Name = "group_id")] public string GroupId { get; set; }
        [DataMember(Name = "group_name")] public string GroupName { get; set; }
    }

    [DataContract]
    public sealed class TrophySummary
    {
        [DataMember(Name = "np_comm_id")] public string NpCommId { get; set; }
        [DataMember(Name = "format")] public string Format { get; set; }
        [DataMember(Name = "total")] public int Total { get; set; }
        [DataMember(Name = "platinum")] public int Platinum { get; set; }
        [DataMember(Name = "gold")] public int Gold { get; set; }
        [DataMember(Name = "silver")] public int Silver { get; set; }
        [DataMember(Name = "bronze")] public int Bronze { get; set; }
        [DataMember(Name = "icon_count")] public int IconCount { get; set; }
        [DataMember(Name = "group_icon_base64")] public string GroupIconBase64 { get; set; }
        [DataMember(Name = "selected_language")] public string SelectedLanguage { get; set; }
        [DataMember(Name = "languages")] public List<string> Languages { get; set; }
        [DataMember(Name = "groups")] public List<KeyValueItem> Groups { get; set; }
        [DataMember(Name = "items")] public List<TrophyItem> Items { get; set; }
    }

    [DataContract]
    public sealed class GamePackageInfo
    {
        [DataMember(Name = "console")] public string Console { get; set; }
        [DataMember(Name = "container")] public string Container { get; set; }
        [DataMember(Name = "title_id")] public string TitleId { get; set; }
        [DataMember(Name = "content_id")] public string ContentId { get; set; }
        [DataMember(Name = "concept_id")] public string ConceptId { get; set; }
        [DataMember(Name = "media_id")] public string MediaId { get; set; }
        [DataMember(Name = "region")] public string Region { get; set; }
        [DataMember(Name = "region_short")] public string RegionShort { get; set; }
        [DataMember(Name = "category")] public string Category { get; set; }
        [DataMember(Name = "distribution")] public string Distribution { get; set; }
        [DataMember(Name = "is_official")] public bool? IsOfficial { get; set; }
        [DataMember(Name = "content_version")] public string ContentVersion { get; set; }
        [DataMember(Name = "master_version")] public string MasterVersion { get; set; }
        [DataMember(Name = "required_firmware")] public string RequiredFirmware { get; set; }
        [DataMember(Name = "sdk_version")] public string SdkVersion { get; set; }
        [DataMember(Name = "drm_type")] public string DrmType { get; set; }
        [DataMember(Name = "pfs_image_summary")] public string PfsImageSummary { get; set; }
        [DataMember(Name = "build_date")] public string BuildDate { get; set; }
        [DataMember(Name = "language_count")] public int? LanguageCount { get; set; }
        [DataMember(Name = "entry_count")] public int? EntryCount { get; set; }
        [DataMember(Name = "background_png_base64")] public string BackgroundPngBase64 { get; set; }
        [DataMember(Name = "media_images")] public List<GameMediaImage> MediaImages { get; set; }
        [DataMember(Name = "files")] public List<GameEntryInfo> Files { get; set; }
        [DataMember(Name = "trophies")] public TrophySummary Trophies { get; set; }
        [DataMember(Name = "raw_params")] public List<KeyValueItem> RawParams { get; set; }
        [DataMember(Name = "suggested_filename")] public string SuggestedFilename { get; set; }
    }

    [DataContract]
    public sealed class PackageInfo
    {
        [DataMember(Name = "kind")] public string Kind { get; set; }
        [DataMember(Name = "kind_label")] public string KindLabel { get; set; }
        [DataMember(Name = "badge")] public string Badge { get; set; }
        [DataMember(Name = "platform")] public string Platform { get; set; }

        [DataMember(Name = "file_name")] public string FileName { get; set; }
        [DataMember(Name = "file_path")] public string FilePath { get; set; }
        [DataMember(Name = "file_size")] public long FileSize { get; set; }
        [DataMember(Name = "file_size_human")] public string FileSizeHuman { get; set; }
        [DataMember(Name = "file_sha256")] public string FileSha256 { get; set; }
        [DataMember(Name = "modified_at")] public string ModifiedAt { get; set; }

        [DataMember(Name = "app_name")] public string AppName { get; set; }
        [DataMember(Name = "package_id")] public string PackageId { get; set; }
        [DataMember(Name = "version_name")] public string VersionName { get; set; }
        [DataMember(Name = "version_code")] public string VersionCode { get; set; }
        [DataMember(Name = "extension_type")] public string ExtensionType { get; set; }
        [DataMember(Name = "publisher")] public string Publisher { get; set; }
        [DataMember(Name = "description")] public string Description { get; set; }

        [DataMember(Name = "min_os")] public string MinOs { get; set; }
        [DataMember(Name = "target_os")] public string TargetOs { get; set; }
        [DataMember(Name = "compile_sdk")] public string CompileSdk { get; set; }
        [DataMember(Name = "architectures")] public List<string> Architectures { get; set; }
        [DataMember(Name = "device_families")] public List<string> DeviceFamilies { get; set; }
        [DataMember(Name = "supported_locales")] public List<string> SupportedLocales { get; set; }
        [DataMember(Name = "icon_png_base64")] public string IconPngBase64 { get; set; }

        [DataMember(Name = "tech_tags")] public List<string> TechTags { get; set; }
        [DataMember(Name = "detected_rules")] public List<DetectedRule> DetectedRules { get; set; }
        [DataMember(Name = "rule_details")] public Dictionary<string, RuleDetail> RuleDetails { get; set; }
        [DataMember(Name = "rules_version")] public string RulesVersion { get; set; }
        [DataMember(Name = "native_libs")] public List<NativeLibInfo> NativeLibs { get; set; }

        [DataMember(Name = "permissions")] public List<string> Permissions { get; set; }
        [DataMember(Name = "permission_details")] public List<PermissionInfo> PermissionDetails { get; set; }
        [DataMember(Name = "size_breakdown")] public List<SizeSegment> SizeBreakdown { get; set; }
        [DataMember(Name = "features_required")] public List<string> FeaturesRequired { get; set; }
        [DataMember(Name = "features_optional")] public List<string> FeaturesOptional { get; set; }
        [DataMember(Name = "launch_activity")] public string LaunchActivity { get; set; }
        [DataMember(Name = "activities_count")] public int ActivitiesCount { get; set; }
        [DataMember(Name = "services_count")] public int ServicesCount { get; set; }
        [DataMember(Name = "receivers_count")] public int ReceiversCount { get; set; }
        [DataMember(Name = "providers_count")] public int ProvidersCount { get; set; }
        [DataMember(Name = "components")] public List<ComponentInfo> Components { get; set; }
        [DataMember(Name = "dex_count")] public int DexCount { get; set; }
        [DataMember(Name = "agp_version")] public string AgpVersion { get; set; }
        [DataMember(Name = "page_16kb_summary")] public string Page16kbSummary { get; set; }
        [DataMember(Name = "debuggable")] public bool? Debuggable { get; set; }
        [DataMember(Name = "allow_backup")] public bool? AllowBackup { get; set; }
        [DataMember(Name = "uses_cleartext_traffic")] public bool? UsesCleartextTraffic { get; set; }
        [DataMember(Name = "extract_native_libs")] public bool? ExtractNativeLibs { get; set; }
        [DataMember(Name = "signature_schemes")] public List<string> SignatureSchemes { get; set; }
        [DataMember(Name = "split_modules")] public List<string> SplitModules { get; set; }
        [DataMember(Name = "split_apks")] public List<string> SplitApks { get; set; }

        [DataMember(Name = "archive_comment")] public string ArchiveComment { get; set; }
        [DataMember(Name = "itunes_metadata")] public ItunesMetadata ItunesMetadata { get; set; }
        [DataMember(Name = "transport_security")] public List<KeyValueItem> TransportSecurity { get; set; }
        [DataMember(Name = "entitlements")] public List<KeyValueItem> Entitlements { get; set; }
        [DataMember(Name = "provisioning")] public ProvisioningInfo Provisioning { get; set; }
        [DataMember(Name = "macho")] public MachoAnalysis Macho { get; set; }
        [DataMember(Name = "embedded_extensions")] public List<EmbeddedExtensionInfo> EmbeddedExtensions { get; set; }
        [DataMember(Name = "privacy_manifest")] public PrivacyManifestInfo PrivacyManifest { get; set; }
        [DataMember(Name = "url_schemes")] public List<string> UrlSchemes { get; set; }
        [DataMember(Name = "query_schemes")] public List<string> QuerySchemes { get; set; }
        [DataMember(Name = "background_modes")] public List<string> BackgroundModes { get; set; }

        [DataMember(Name = "game")] public GamePackageInfo Game { get; set; }

        [DataMember(Name = "certificates")] public List<CertificateInfo> Certificates { get; set; }
        [DataMember(Name = "extra_fields")] public List<KeyValueItem> ExtraFields { get; set; }
        [DataMember(Name = "warnings")] public List<string> Warnings { get; set; }
    }
}
