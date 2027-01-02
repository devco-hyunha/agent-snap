//! CORS 허용 목록 검증 시험. 로컬 루프백과 Tauri 출처만 반사하고 외부 출처는 차단.

use std::sync::Arc;

use snap_core::consts::server::CORS_ALLOWED_HEADERS;
use snap_core::consts::server::CORS_ALLOWED_METHODS;
use snap_core::consts::server::CORS_EXPOSED_HEADERS;
use snap_core::consts::server::CORS_PREFLIGHT_MAX_AGE;
use snap_core::server::approval::ApprovalBoard;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;

const TOKEN: &str = "cors-token";

/// 허용 목록 출처는 같은 Origin 값으로 반사.
#[test]
fn cors_allows_loopback_and_tauri_origins() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );
    let allowed = [
        "http://localhost",
        "http://localhost:55345",
        "https://localhost:55345",
        "http://127.0.0.1",
        "http://127.0.0.1:55345",
        "https://127.0.0.1:55345",
        "http://[::1]",
        "http://[::1]:55345",
        "https://[::1]:55345",
        "tauri://localhost",
        "http://tauri.localhost",
        "https://tauri.localhost",
    ];
    for origin in allowed {
        let header = request_acao_header(&fixture.addr, Some(origin));
        assert_eq!(header.as_deref(), Some(origin), "origin={origin}");
    }
}

/// 외부 출처·유사 접두·비정상 포트·Origin 누락은 CORS 허용 헤더 미반사.
#[test]
fn cors_blocks_external_and_spoofed_origins() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );
    let blocked = [
        None,
        Some("https://evil.example"),
        Some("http://localhost.evil.com"),
        Some("http://127.0.0.1.evil.com"),
        Some("http://localhost:55345/evil"),
        Some("http://localhost:99999"),
        Some("http://localhost:0"),
        Some("http://localhost@evil.com"),
        Some("http://tauri.localhost.evil.com"),
        Some("http://tauri.localhost:1234"),
    ];
    for origin in blocked {
        let header = request_acao_header(&fixture.addr, origin);
        assert_eq!(header, None, "origin={origin:?}");
    }
}

/// 지정 Origin으로 요청을 보내고 Access-Control-Allow-Origin 값 조회.
#[allow(clippy::expect_used)]
fn request_acao_header(addr: &str, origin: Option<&str>) -> Option<String> {
    let client = reqwest::blocking::Client::new();
    let mut request = client
        .get(format!("http://{addr}/sessions"))
        .header("Authorization", format!("Bearer {TOKEN}"));
    if let Some(origin) = origin {
        request = request.header("Origin", origin);
    }
    let response = request.send().expect("send cors test request");
    response
        .headers()
        .get("access-control-allow-origin")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// 허용 출처의 OPTIONS 프리플라이트 요청은 204와 허용 메서드·헤더·캐시 시간 반환.
#[test]
#[allow(clippy::expect_used)]
fn cors_preflight_allows_loopback_and_tauri_origins() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );
    let client = reqwest::blocking::Client::new();
    for origin in [
        "http://tauri.localhost",
        "tauri://localhost",
        "http://localhost:55345",
    ] {
        let response = client
            .request(
                reqwest::Method::OPTIONS,
                format!("http://{}/sessions", fixture.addr),
            )
            .header("Origin", origin)
            .header("Access-Control-Request-Method", "POST")
            .header(
                "Access-Control-Request-Headers",
                "authorization, content-type",
            )
            .send()
            .expect("send cors preflight request");
        assert_eq!(response.status().as_u16(), 204, "origin={origin}");
        assert_eq!(
            header_str(&response, "access-control-allow-origin"),
            Some(origin)
        );
        assert_eq!(
            header_str(&response, "access-control-allow-methods"),
            Some(CORS_ALLOWED_METHODS)
        );
        assert_eq!(
            header_str(&response, "access-control-allow-headers"),
            Some(CORS_ALLOWED_HEADERS)
        );
        assert_eq!(
            header_str(&response, "access-control-max-age"),
            Some(CORS_PREFLIGHT_MAX_AGE)
        );
    }
}

/// 외부 출처의 OPTIONS 프리플라이트 요청은 CORS 허용 헤더 미반사.
#[test]
#[allow(clippy::expect_used)]
fn cors_preflight_blocks_external_origin() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );
    let client = reqwest::blocking::Client::new();
    let response = client
        .request(
            reqwest::Method::OPTIONS,
            format!("http://{}/sessions", fixture.addr),
        )
        .header("Origin", "https://evil.example")
        .header("Access-Control-Request-Method", "GET")
        .send()
        .expect("send blocked cors preflight request");
    assert_eq!(header_str(&response, "access-control-allow-origin"), None);
    assert_eq!(header_str(&response, "access-control-allow-methods"), None);
    assert_eq!(header_str(&response, "access-control-allow-headers"), None);
}

/// 허용 출처 일반 응답은 SSE 재연결용 retry 헤더 노출.
#[test]
#[allow(clippy::expect_used)]
fn cors_exposes_retry_header_for_allowed_origin() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(format!("http://{}/sessions", fixture.addr))
        .header("Authorization", format!("Bearer {TOKEN}"))
        .header("Origin", "http://tauri.localhost")
        .send()
        .expect("send cors expose header request");
    assert_eq!(
        header_str(&response, "access-control-expose-headers"),
        Some(CORS_EXPOSED_HEADERS)
    );
}

/// 응답 헤더 문자열 값 조회.
fn header_str<'a>(response: &'a reqwest::blocking::Response, name: &str) -> Option<&'a str> {
    response.headers().get(name).and_then(|v| v.to_str().ok())
}
