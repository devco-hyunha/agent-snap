//! CORS 허용 출처 판별과 응답 헤더 미들웨어.
//! 로컬 루프백과 Tauri 앱 출처만 허용하고 임의 외부 출처 반사 금지.

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;

use crate::consts::server::CORS_ALLOWED_EXACT_ORIGINS;
use crate::consts::server::CORS_ALLOWED_LOOPBACK_HOSTS;

/// 허용 목록에 든 Origin일 때만 CORS 허용 헤더 설정.
pub(super) async fn allow_origin_middleware(req: Request, next: Next) -> Response {
    let allowed = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .filter(|origin| is_allowed_origin(origin))
        .and_then(|origin| HeaderValue::from_str(origin).ok());

    let mut res = next.run(req).await;
    if let Some(origin) = allowed {
        res.headers_mut()
            .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        res.headers_mut()
            .append(header::VARY, HeaderValue::from_static("Origin"));
    }
    res
}

/// Origin 문자열의 허용 여부 판별.
pub(crate) fn is_allowed_origin(origin: &str) -> bool {
    if CORS_ALLOWED_EXACT_ORIGINS.contains(&origin) {
        return true;
    }
    let Some(host_port) = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    else {
        return false;
    };
    is_allowed_loopback_host_port(host_port)
}

/// 루프백 호스트 단독 또는 유효 포트 조합 여부 확인.
fn is_allowed_loopback_host_port(host_port: &str) -> bool {
    for host in CORS_ALLOWED_LOOPBACK_HOSTS {
        if host_port == host {
            return true;
        }
        let Some(rest) = host_port.strip_prefix(host) else {
            continue;
        };
        let Some(port) = rest.strip_prefix(':') else {
            continue;
        };
        if port.bytes().all(|byte| byte.is_ascii_digit())
            && port.parse::<u16>().is_ok_and(|value| value > 0)
        {
            return true;
        }
    }
    false
}
