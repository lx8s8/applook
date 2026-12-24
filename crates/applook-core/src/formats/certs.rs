//! 纯 Rust X.509 证书与 PKCS#7 证书块提取工具（兼容 APK 与 Apple Provisioning Profile）

use chrono::{DateTime, Duration, Utc};
use sha2::{Digest, Sha256};
use x509_parser::prelude::*;

use crate::model::{CertificateInfo, ExpireStatus};

/// 解析单个 DER 编码的 X.509 证书
pub fn parse_der_certificate(der: &[u8]) -> Option<CertificateInfo> {
    let (_, cert) = X509Certificate::from_der(der).ok()?;
    Some(build_cert_info(&cert, der))
}

/// 从 PKCS#7 / CMS 签名块（如 APK 的 META-INF/*.RSA / *.DSA / *.EC）中提取嵌套的 X.509 证书
pub fn extract_pkcs7_certificates(pkcs7: &[u8]) -> Vec<CertificateInfo> {
    let mut certs = Vec::new();
    let mut seen_sha = std::collections::HashSet::new();

    // 先尝试整个缓冲区直接作为 X.509 DER 解析
    if let Some(c) = parse_der_certificate(pkcs7) {
        if let Some(sha) = &c.sha256 {
            seen_sha.insert(sha.clone());
        }
        certs.push(c);
        return certs;
    }

    // 在 PKCS#7 SignedData 的 ASN.1 结构中扫描 SEQUENCE(0x30) 起始的 X.509 Certificate
    let mut i = 0usize;
    while i + 16 < pkcs7.len() {
        if pkcs7[i] == 0x30 {
            if let Some(total_len) = asn1_sequence_len(&pkcs7[i..]) {
                if total_len >= 128 && i + total_len <= pkcs7.len() {
                    let candidate = &pkcs7[i..i + total_len];
                    if let Ok((rem, cert)) = X509Certificate::from_der(candidate) {
                        if rem.is_empty() {
                            let info = build_cert_info(&cert, candidate);
                            let key = info.sha256.clone().unwrap_or_default();
                            if seen_sha.insert(key) {
                                certs.push(info);
                            }
                            i += total_len;
                            continue;
                        }
                    }
                }
            }
        }
        i += 1;
    }

    certs
}

/// 根据过期时间计算 Valid / Expiring（30天内）/ Expired 状态
pub fn compute_expire_status(not_after: DateTime<Utc>) -> ExpireStatus {
    let now = Utc::now();
    if not_after < now {
        ExpireStatus::Expired
    } else if not_after < now + Duration::days(30) {
        ExpireStatus::Expiring
    } else {
        ExpireStatus::Valid
    }
}

fn build_cert_info(cert: &X509Certificate<'_>, der: &[u8]) -> CertificateInfo {
    let subject_cn = cert
        .subject()
        .iter_common_name()
        .next()
        .and_then(|a| a.as_str().ok())
        .map(|s| s.to_string());
    let subject_org = cert
        .subject()
        .iter_organization()
        .next()
        .and_then(|a| a.as_str().ok())
        .map(|s| s.to_string());
    let subject = subject_cn
        .clone()
        .or_else(|| subject_org.clone())
        .unwrap_or_else(|| cert.subject().to_string());

    let issuer = cert
        .issuer()
        .iter_common_name()
        .next()
        .and_then(|a| a.as_str().ok())
        .map(|s| s.to_string())
        .or_else(|| {
            let s = cert.issuer().to_string();
            (!s.is_empty()).then_some(s)
        });

    let serial = Some(cert.raw_serial_as_string());

    let nb_ts = cert.validity().not_before.timestamp();
    let na_ts = cert.validity().not_after.timestamp();
    let not_before = DateTime::<Utc>::from_timestamp(nb_ts, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M UTC").to_string());
    let (not_after, expire_status) = match DateTime::<Utc>::from_timestamp(na_ts, 0) {
        Some(dt) => (
            Some(dt.format("%Y-%m-%d %H:%M UTC").to_string()),
            Some(compute_expire_status(dt)),
        ),
        None => (None, Some(ExpireStatus::Unknown)),
    };

    let hex_colon = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(":")
    };
    let sha256 = hex_colon(Sha256::digest(der).as_slice());
    let sha1 = hex_colon(sha1::Sha1::digest(der).as_slice());
    let md5 = hex_colon(md5::Md5::digest(der).as_slice());

    CertificateInfo {
        subject,
        issuer,
        organization: subject_org,
        serial,
        not_before,
        not_after,
        expire_status,
        sha256: Some(sha256),
        sha1: Some(sha1),
        md5: Some(md5),
        scheme: None,
    }
}

/// 读取 ASN.1 DER TLV 头部总长度（含 tag 与 length 字段）
fn asn1_sequence_len(buf: &[u8]) -> Option<usize> {
    if buf.len() < 2 || buf[0] != 0x30 {
        return None;
    }
    let b1 = buf[1];
    if (b1 & 0x80) == 0 {
        Some(2 + b1 as usize)
    } else {
        let count = (b1 & 0x7F) as usize;
        if count == 0 || count > 4 || buf.len() < 2 + count {
            return None;
        }
        let mut len = 0usize;
        for &b in &buf[2..2 + count] {
            len = (len << 8) | (b as usize);
        }
        Some(2 + count + len)
    }
}
