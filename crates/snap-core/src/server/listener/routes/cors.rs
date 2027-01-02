//! CORS 허용 출처 판별, 프리플라이트 응답 및 응답 헤더 미들웨어.
//! 로컬 루프백과 Tauri 앱 출처만 허용하고 임의 외부 출처 반사 금지.

use axum::extract::Request;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::consts::server as cors_consts;

/// 허용 목록에 든 Origin일 때 프리플라이트 응답과 CORS 허용 헤더 설정.
pub(super) async fn allow_origin_middleware(req: Request, next: Next) -> Response {
    let allowed = allowed_origin_header(&req);

    if req.method() == Method::OPTIONS
        && let Some(origin) = allowed
    {
        return preflight_response(origin);
    }

    let mut res = next.run(req).await;
    if let Some(origin) = allowed {
        let headers = res.headers_mut();
        headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        headers.insert(
            header::ACCESS_CONTROL_EXPOSE_HEADERS,
            HeaderValue::from_static(cors_consts::CORS_EXPOSED_HEADERS),
        );
        headers.append(header::VARY, HeaderValue::from_static("Origin"));
    }
    res
}

/// 요청의 단일 Origin 헤더가 허용 목록에 들면 헤더 값 반환.
fn allowed_origin_header(req: &Request) -> Option<HeaderValue> {
    let mut origins = req.headers().get_all(header::ORIGIN).iter();
    let first = origins.next()?;
    if origins.next().is_some() {
        return None;
    }
    let origin = first.to_str().ok().filter(|v| is_allowed_origin(v))?;
    HeaderValue::from_str(origin).ok()
}

/// 허용 출처의 OPTIONS 프리플라이트 204 응답 조립.
fn preflight_response(origin: HeaderValue) -> Response {
    let mut res = StatusCode::NO_CONTENT.into_response();
    let headers = res.headers_mut();
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static(cors_consts::CORS_ALLOWED_METHODS),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static(cors_consts::CORS_ALLOWED_HEADERS),
    );
    headers.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static(cors_consts::CORS_PREFLIGHT_MAX_AGE),
    );
    headers.append(header::VARY, HeaderValue::from_static("Origin"));
    res
}

/// Origin 문자열의 허용 여부 판별.
pub(crate) fn is_allowed_origin(origin: &str) -> bool {
    if cors_consts::CORS_ALLOWED_EXACT_ORIGINS.contains(&origin) {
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
    for host in cors_consts::CORS_ALLOWED_LOOPBACK_HOSTS {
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
