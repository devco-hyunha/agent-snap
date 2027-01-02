//! `Host` 헤더 검증 미들웨어. 허용된 로컬 호스트 외 요청을 차단해 DNS 리바인딩 방어.
//! 루프백 호스트(`localhost`·`127.0.0.1`·`[::1]`, 선택적 포트)만 통과시키고 외부·비UTF8 호스트는 403 거부.

use axum::body::Body;
use axum::http::Request;
use axum::http::StatusCode;
use axum::http::header;
use axum::middleware::Next;
use axum::response::IntoResponse;
use axum::response::Response;

use crate::consts::server::HOST_ALLOWED_LOOPBACK;

/// `Host` 헤더 값이 허용된 루프백 호스트인지 대소문자 무관하게 판별.
#[must_use]
pub(crate) fn is_allowed_host(host: &str) -> bool {
    let lowered = host.trim().to_ascii_lowercase();
    if lowered.is_empty() {
        return false;
    }
    for allowed in HOST_ALLOWED_LOOPBACK {
        if lowered == allowed {
            return true;
        }
        if let Some(rest) = lowered.strip_prefix(allowed)
            && let Some(port) = rest.strip_prefix(':')
            && !port.is_empty()
            && port.bytes().all(|b| b.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

/// 모든 HTTP 요청의 `Host` 헤더를 검사하는 Axum 미들웨어.
pub(crate) async fn host_guard_middleware(req: Request<Body>, next: Next) -> Response {
    if let Some(raw) = req.headers().get(header::HOST) {
        let Ok(host) = raw.to_str() else {
            return StatusCode::FORBIDDEN.into_response();
        };
        if !is_allowed_host(host) {
            return StatusCode::FORBIDDEN.into_response();
        }
    }
    next.run(req).await
}
