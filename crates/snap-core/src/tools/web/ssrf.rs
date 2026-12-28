//! 웹 요청 SSRF 검증. 금지 스킴·호스트·DNS 해석 결과를 확인하고 연결 주소를 고정함.
//! IPv4·IPv6 대역 차단 정책은 `ip_policy`, 반환 타입은 `ssrf_types`가 맡음.

use std::net::IpAddr;
use std::net::SocketAddr;
use std::time::Duration;

use reqwest::Url;
use tokio::net::lookup_host;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::locale::web::WEB_FETCH_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::web::ip_policy::is_blocked_ip;
use crate::tools::web::ssrf_types::ValidatedTarget;

/// 주소를 해석·검증하고 SSRF 차단 여부를 확인함. DNS 대기도 타임아웃과 취소를 따름.
pub(super) async fn validate_target(
    raw_url: &str,
    allow_loopback: bool,
    wait: Duration,
    cancel: &CancellationToken,
) -> Result<ValidatedTarget, ToolOutcome> {
    let url = Url::parse(raw_url).map_err(|_| failure(WEB_FETCH_FAILED.to_owned()))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(failure(WEB_FETCH_FAILED.to_owned()));
    }
    let host_str = url
        .host_str()
        .ok_or_else(|| failure(WEB_FETCH_FAILED.to_owned()))?;
    let port = url
        .port_or_known_default()
        .ok_or_else(|| failure(WEB_FETCH_FAILED.to_owned()))?;
    let host = host_str.trim_matches(['[', ']']).to_owned();
    let normalized = host.trim_end_matches('.').to_ascii_lowercase();
    if !allow_loopback && (normalized == "localhost" || normalized.ends_with(".localhost")) {
        return Err(failure(WEB_FETCH_FAILED.to_owned()));
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_blocked_ip(ip, allow_loopback) {
            return Err(failure(WEB_FETCH_FAILED.to_owned()));
        }
        return Ok(ValidatedTarget {
            url,
            host,
            addrs: Vec::new(),
        });
    }
    let addrs: Vec<SocketAddr> = {
        let resolved = tokio::select! {
            () = cancel.cancelled() => return Err(failure(WEB_FETCH_FAILED.to_owned())),
            res = timeout(wait, lookup_host((host.as_str(), port))) => res,
        };
        match resolved {
            Ok(Ok(iter)) => iter.collect(),
            Ok(Err(_)) | Err(_) => return Err(failure(WEB_FETCH_FAILED.to_owned())),
        }
    };
    if addrs.is_empty()
        || addrs
            .iter()
            .any(|addr| is_blocked_ip(addr.ip(), allow_loopback))
    {
        return Err(failure(WEB_FETCH_FAILED.to_owned()));
    }
    Ok(ValidatedTarget { url, host, addrs })
}
