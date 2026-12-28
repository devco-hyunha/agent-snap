//! 터미널 WebSocket 브리지 책임 시험. 쿼리 토큰 가드, 명령 해석, 라우트 배선을 확인한다.

use std::sync::Arc;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::terminal::bridge::query_token_allowed;
use snap_core::server::terminal::types::ClientCommand;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;

const TOKEN: &str = "terminal-bridge-token";

/// 토큰 정책이 있으면 쿼리 토큰 일치만 통과하고, 없으면 아무나 통과한다.
#[test]
fn query_token_guard_matches_policy() {
    assert!(query_token_allowed(None, ""));
    assert!(query_token_allowed(Some("token=abc"), "abc"));
    assert!(!query_token_allowed(None, "abc"));
    assert!(!query_token_allowed(Some("token=bad"), "abc"));
    assert!(query_token_allowed(Some("other=1&token=abc"), "abc"));
}

/// 클라이언트 명령은 입력·리사이즈 두 가지 JSON만 해석하고 그 외는 거부한다.
#[test]
fn client_command_parses_input_and_resize() {
    let input = serde_json::from_str::<ClientCommand>(r#"{"kind":"input","data":"ls\r"}"#);
    assert!(matches!(input, Ok(ClientCommand::Input { data }) if data == "ls\r"));

    let resize = serde_json::from_str::<ClientCommand>(r#"{"kind":"resize","cols":100,"rows":30}"#);
    assert!(matches!(
        resize,
        Ok(ClientCommand::Resize {
            cols: 100,
            rows: 30
        })
    ));

    assert!(serde_json::from_str::<ClientCommand>(r#"{"kind":"delete"}"#).is_err());
}

/// 라우트 배선: 업그레이드 요청에서 토큰 없거나 틀리면 401, 맞으면 101로 업그레이드된다.
/// 업그레이드 헤더 없는 일반 요청은 axum이 인증 전에 400으로 거절한다(WebSocket이 될 수 없음).
#[allow(clippy::expect_used)]
#[test]
fn terminal_route_guards_upgrade_requests() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );

    let plain = reqwest::blocking::Client::new()
        .get(format!("http://{}/terminals", fixture.addr))
        .send()
        .expect("send plain request");
    assert_eq!(plain.status().as_u16(), 400);

    let missing = upgrade_request(&fixture.addr, None)
        .send()
        .expect("send upgrade without token");
    assert_eq!(missing.status().as_u16(), 401);

    let wrong = upgrade_request(&fixture.addr, Some("bad"))
        .send()
        .expect("send upgrade with wrong token");
    assert_eq!(wrong.status().as_u16(), 401);

    let valid = upgrade_request(&fixture.addr, Some(TOKEN))
        .send()
        .expect("send upgrade with valid token");
    assert_eq!(valid.status().as_u16(), 101);

    // 외부 Origin은 유효 토큰이 있어도 403으로 차단.
    let evil_origin = upgrade_request(&fixture.addr, Some(TOKEN))
        .header("Origin", "https://evil.example")
        .send()
        .expect("send upgrade with evil origin");
    assert_eq!(evil_origin.status().as_u16(), 403);

    // 허용된 로컬 Origin은 101로 통과.
    let local_origin = upgrade_request(&fixture.addr, Some(TOKEN))
        .header("Origin", "http://localhost:55345")
        .send()
        .expect("send upgrade with local origin");
    assert_eq!(local_origin.status().as_u16(), 101);
}

/// WebSocket 업그레이드 헤더를 실은 GET 요청을 만든다.
fn upgrade_request(addr: &str, token: Option<&str>) -> reqwest::blocking::RequestBuilder {
    let path = match token {
        Some(value) => format!("/terminals?token={value}"),
        None => "/terminals".to_owned(),
    };
    reqwest::blocking::Client::new()
        .get(format!("http://{addr}{path}"))
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ==")
}
