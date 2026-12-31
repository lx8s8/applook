//! 跨平台 GitHub Releases 版本检测、SemVer 对比与 SHA256SUMS 校验引擎
//! - 复用 `crate::net::HttpClient`，零额外 TLS 依赖，统一 macOS / Windows / Linux / CLI 更新检测逻辑

use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::net::{DefaultHttpClient, HttpClient, HttpFetchOutcome};

/// 默认 GitHub 仓库标识
pub const DEFAULT_REPO: &str = "lx8s8/applook";
/// Release JSON 响应大小上限（1 MB）
const MAX_RELEASE_JSON_BYTES: usize = 1024 * 1024;
/// 更新检查超时时间（毫秒）
const UPDATE_TIMEOUT_MS: u64 = 10_000;

/// GitHub Release 资产条目
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseAssetInfo {
    pub name: String,
    pub download_url: String,
    pub size: u64,
}

/// 统一更新检查结果载荷（直接可被 Swift / C# / Linux 前端消费）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub ok: bool,
    pub has_update: bool,
    pub current_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_url: Option<String>,
    pub assets: Vec<ReleaseAssetInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// 语义化版本号对比：当 `remote` 严格大于 `local` 时返回 true
/// 兼容 `v0.4.2`、`0.4.2-beta.1` 等前缀与预发布标签格式
pub fn is_newer_version(remote: &str, local: &str) -> bool {
    let parse_nums = |s: &str| -> Vec<u64> {
        s.trim()
            .trim_start_matches(['v', 'V'])
            .split('-')
            .next()
            .unwrap_or("")
            .split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let r = parse_nums(remote);
    let l = parse_nums(local);
    let max_len = r.len().max(l.len());
    for i in 0..max_len {
        let rv = *r.get(i).unwrap_or(&0);
        let lv = *l.get(i).unwrap_or(&0);
        if rv != lv {
            return rv > lv;
        }
    }
    // 主版本号相同时，正式版高于带 `-` 预发布版
    let r_pre = remote.contains('-');
    let l_pre = local.contains('-');
    !r_pre && l_pre
}

/// 使用默认跨平台 HTTP 客户端检查 GitHub Releases 最新版本
pub fn check_latest_release(current_version: &str, repo: Option<&str>) -> UpdateCheckResult {
    let client = DefaultHttpClient;
    check_latest_release_with_client(current_version, repo, &client)
}

/// 使用指定 HTTP 客户端检查 GitHub Releases 最新版本（便于离线单元测试）
pub fn check_latest_release_with_client<C: HttpClient>(
    current_version: &str,
    repo: Option<&str>,
    client: &C,
) -> UpdateCheckResult {
    let resolved_repo = repo
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            std::env::var("APPLOOK_REPO")
                .ok()
                .filter(|s| !s.trim().is_empty())
        })
        .unwrap_or_else(|| DEFAULT_REPO.to_string());

    let fallback_url = format!("https://github.com/{resolved_repo}/releases");
    let api_url = std::env::var("APPLOOK_UPDATE_API")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("https://api.github.com/repos/{resolved_repo}/releases/latest"));

    let raw = match client.get(&api_url, UPDATE_TIMEOUT_MS, MAX_RELEASE_JSON_BYTES) {
        HttpFetchOutcome::Ok(bytes) => bytes,
        HttpFetchOutcome::NotFound => {
            return UpdateCheckResult {
                ok: false,
                has_update: false,
                current_version: current_version.to_string(),
                tag: None,
                name: None,
                body: None,
                html_url: Some(fallback_url),
                assets: Vec::new(),
                error: Some("GitHub Releases API returned 404".to_string()),
            };
        }
        HttpFetchOutcome::TransportError => {
            return UpdateCheckResult {
                ok: false,
                has_update: false,
                current_version: current_version.to_string(),
                tag: None,
                name: None,
                body: None,
                html_url: Some(fallback_url),
                assets: Vec::new(),
                error: Some("Unable to reach GitHub Releases".to_string()),
            };
        }
    };

    let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&raw) else {
        return UpdateCheckResult {
            ok: false,
            has_update: false,
            current_version: current_version.to_string(),
            tag: None,
            name: None,
            body: None,
            html_url: Some(fallback_url),
            assets: Vec::new(),
            error: Some("Invalid release metadata JSON".to_string()),
        };
    };

    let tag = parsed
        .get("tag_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let Some(tag_str) = tag else {
        return UpdateCheckResult {
            ok: false,
            has_update: false,
            current_version: current_version.to_string(),
            tag: None,
            name: None,
            body: None,
            html_url: Some(fallback_url),
            assets: Vec::new(),
            error: Some("Release metadata missing tag_name".to_string()),
        };
    };

    let name = parsed
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| tag_str.clone());

    let body = parsed
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let html_url = parsed
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://github.com/{resolved_repo}/releases/tag/{tag_str}"));

    let mut assets = Vec::new();
    if let Some(arr) = parsed.get("assets").and_then(|v| v.as_array()) {
        for a in arr {
            let aname = a.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
            let aurl = a
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let asize = a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            if !aname.is_empty() && !aurl.is_empty() {
                assets.push(ReleaseAssetInfo {
                    name: aname.to_string(),
                    download_url: aurl.to_string(),
                    size: asize,
                });
            }
        }
    }

    let has_update = is_newer_version(&tag_str, current_version);

    UpdateCheckResult {
        ok: true,
        has_update,
        current_version: current_version.to_string(),
        tag: Some(tag_str),
        name: Some(name),
        body: Some(body),
        html_url: Some(html_url),
        assets,
        error: None,
    }
}

/// 解析标准 `SHA256SUMS.txt` 并查找指定资产文件名的期望 64 位小写 SHA-256 哈希
pub fn find_expected_sha256_in_sums(sums_text: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.trim();
    if target.is_empty() {
        return None;
    }
    for raw_line in sums_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(fname_raw) = parts.next() else {
            continue;
        };
        let fname = fname_raw.trim_start_matches('*');
        let base = Path::new(fname)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(fname);
        if hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && (fname.eq_ignore_ascii_case(target) || base.eq_ignore_ascii_case(target))
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// 对下载的本地安装包执行流式 SHA-256 校验，并与 `SHA256SUMS.txt` 内容比对
pub fn verify_file_against_sha256_sums(
    file_path: &Path,
    asset_name: &str,
    sums_text: &str,
) -> Result<String, String> {
    let expected = find_expected_sha256_in_sums(sums_text, asset_name)
        .ok_or_else(|| format!("SHA256SUMS 中未找到 {asset_name} 的校验项"))?;

    let mut f = File::open(file_path).map_err(|e| format!("无法打开待校验文件: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("读取校验文件失败: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let actual: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if actual != expected {
        return Err(format!(
            "SHA-256 校验不匹配（期望 {expected}，实际 {actual}）"
        ));
    }
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct MockReleaseClient(HttpFetchOutcome);
    impl HttpClient for MockReleaseClient {
        fn get(&self, _url: &str, _timeout_ms: u64, _max_bytes: usize) -> HttpFetchOutcome {
            self.0.clone()
        }
    }

    #[test]
    fn test_semver_and_sha256_sums_verification() {
        assert!(is_newer_version("v0.5.0", "0.4.2"));
        assert!(is_newer_version("0.4.3", "0.4.2"));
        assert!(is_newer_version("0.4.2", "0.4.2-rc1"));
        assert!(!is_newer_version("v0.4.2", "0.4.2"));
        assert!(!is_newer_version("v0.4.1", "0.4.2"));

        let release_json = br#"{
            "tag_name": "v0.5.0",
            "name": "AppLook v0.5.0",
            "body": "Unified core",
            "html_url": "https://github.com/lx8s8/applook/releases/tag/v0.5.0",
            "assets": [
                {"name": "AppLook-macOS-universal.zip", "browser_download_url": "https://example.com/mac.zip", "size": 12345},
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.com/SHA256SUMS.txt", "size": 256}
            ]
        }"#
        .to_vec();
        let res = check_latest_release_with_client(
            "0.4.2",
            Some("lx8s8/applook"),
            &MockReleaseClient(HttpFetchOutcome::Ok(release_json)),
        );
        assert!(res.ok);
        assert!(res.has_update);
        assert_eq!(res.tag.as_deref(), Some("v0.5.0"));
        assert_eq!(res.assets.len(), 2);

        // 验证流式 SHA256SUMS 校验（含 `*dist/` 路径前缀兼容）
        let tmp = std::env::temp_dir().join(format!("applook_upd_test_{}.bin", std::process::id()));
        fs::write(&tmp, b"applook-release-payload").unwrap();
        let mut h = Sha256::new();
        h.update(b"applook-release-payload");
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        let sums = format!("{hex}  *dist/AppLook-macOS-universal.zip\n");
        assert_eq!(
            verify_file_against_sha256_sums(&tmp, "AppLook-macOS-universal.zip", &sums).unwrap(),
            hex
        );
        assert!(verify_file_against_sha256_sums(&tmp, "AppLook-macOS-universal.zip", "0000000000000000000000000000000000000000000000000000000000000000  AppLook-macOS-universal.zip").is_err());
        let _ = fs::remove_file(&tmp);
    }
}
