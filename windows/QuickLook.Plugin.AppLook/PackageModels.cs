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
    public sealed class PackageInfo
    {
        [DataMember(Name = "kind")] public string Kind { get; set; }
        [DataMember(Name = "kind_label")] public string KindLabel { get; set; }
        [DataMember(Name = "badge")] public string Badge { get; set; }
        [DataMember(Name = "platform")] public string Platform { get; set; }

        [DataMember(Name = "file_name")] public string FileName { get; set; }
        [DataMember(Name = "file_size")] public long FileSize { get; set; }
        [DataMember(Name = "file_size_human")] public string FileSizeHuman { get; set; }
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

        [DataMember(Name = "permissions")] public List<string> Permissions { get; set; }
        [DataMember(Name = "features_required")] public List<string> FeaturesRequired { get; set; }
        [DataMember(Name = "features_optional")] public List<string> FeaturesOptional { get; set; }
        [DataMember(Name = "launch_activity")] public string LaunchActivity { get; set; }
        [DataMember(Name = "activities_count")] public int ActivitiesCount { get; set; }
        [DataMember(Name = "services_count")] public int ServicesCount { get; set; }
        [DataMember(Name = "receivers_count")] public int ReceiversCount { get; set; }
        [DataMember(Name = "providers_count")] public int ProvidersCount { get; set; }
        [DataMember(Name = "debuggable")] public bool? Debuggable { get; set; }
        [DataMember(Name = "signature_schemes")] public List<string> SignatureSchemes { get; set; }
        [DataMember(Name = "split_modules")] public List<string> SplitModules { get; set; }
        [DataMember(Name = "split_apks")] public List<string> SplitApks { get; set; }

        [DataMember(Name = "archive_comment")] public string ArchiveComment { get; set; }
        [DataMember(Name = "itunes_metadata")] public ItunesMetadata ItunesMetadata { get; set; }
        [DataMember(Name = "transport_security")] public List<KeyValueItem> TransportSecurity { get; set; }
        [DataMember(Name = "entitlements")] public List<KeyValueItem> Entitlements { get; set; }
        [DataMember(Name = "provisioning")] public ProvisioningInfo Provisioning { get; set; }

        [DataMember(Name = "certificates")] public List<CertificateInfo> Certificates { get; set; }
        [DataMember(Name = "extra_fields")] public List<KeyValueItem> ExtraFields { get; set; }
        [DataMember(Name = "warnings")] public List<string> Warnings { get; set; }
    }
}
