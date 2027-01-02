//! `@url` 컨텍스트 주입기. 사용자 직접 명시 URL의 IPv4-mapped·DNS SSRF 차단 및 상한 읽기.

use std::net::IpAddr;
use std::time::Duration;

use crate::consts::server::CONTEXT_FILE_MAX_BYTES;
use crate::session::redact_text;

/// `@url` 요청 타임아웃(초).
const URL_FETCH_TIMEOUT_SECS: u64 = 15;

/// URL이 `http`/`https`이고 로컬·루프백·사설 IP가 아닌지 정적 SSRF 검증.
#[must_use]
pub fn is_safe_public_url(raw: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(raw.trim()) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let lower = host.to_ascii_lowercase();
    if lower == "localhost"
        || lower.ends_with(".localhost")
        || lower.ends_with(".local")
        || lower == "0.0.0.0"
    {
        return false;
    }
    if let Ok(ip) = host.trim_matches(['[', ']']).parse::<IpAddr>() {
        return is_public_ip(ip);
    }
    true
}

/// 공인 IP 여부 판별(IPv4-mapped IPv6·루프백·사설·링크로컬·미지정 주소 차단).
#[must_use]
pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            !v4.is_loopback()
                && !v4.is_private()
                && !v4.is_link_local()
                && !v4.is_unspecified()
                && !v4.is_broadcast()
                && !v4.is_documentation()
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public_ip(IpAddr::V4(v4));
            }
            !v6.is_loopback()
                && !v6.is_unspecified()
                && !v6.is_unique_local()
                && !v6.is_unicast_link_local()
        }
    }
}

/// 호스트 DNS 해석 결과의 모든 IP가 공인 IP인지 검증.
async fn verify_dns_public(parsed: &reqwest::Url) -> bool {
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let port = parsed.port_or_known_default().unwrap_or(80);
    let Ok(addrs) = tokio::net::lookup_host((host, port)).await else {
        return false;
    };
    let mut found = false;
    for addr in addrs {
        found = true;
        if !is_public_ip(addr.ip()) {
            return false;
        }
    }
    found
}

/// `@url`: 정적·DNS SSRF 검증 후 스트리밍 상한 읽기로 본문 주입.
pub(super) async fn inject_url(raw_url: &str) -> Option<String> {
    if !is_safe_public_url(raw_url) {
        return None;
    }
    let parsed = reqwest::Url::parse(raw_url.trim()).ok()?;
    if !verify_dns_public(&parsed).await {
        return None;
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(URL_FETCH_TIMEOUT_SECS))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()?;
    let mut resp = client.get(parsed).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let mut buf = Vec::with_capacity(CONTEXT_FILE_MAX_BYTES.min(8192));
    while let Ok(Some(chunk)) = resp.chunk().await {
        let take = (CONTEXT_FILE_MAX_BYTES.saturating_sub(buf.len())).min(chunk.len());
        buf.extend_from_slice(&chunk[..take]);
        if buf.len() >= CONTEXT_FILE_MAX_BYTES {
            break;
        }
    }
    let safe = redact_text(&String::from_utf8_lossy(&buf));
    Some(format!(
        "### Context url: {}\n```\n{safe}\n```",
        raw_url.trim()
    ))
}
