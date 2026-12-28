//! 사이드 채팅 라우트 왕복 시험. 인증 거부·본문 거부·범위 거부를 확인한다.
//! 모델 단발 실행은 실제 모델이 없으므로 왕복 성공 경로는 수동 검증으로 대체한다.

use std::sync::Arc;

use snap_core::server::approval::ApprovalBoard;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::workspace::workspace;

const TOKEN: &str = "side-token";

/// 왕복: 존재하지 않는 세션의 사이드 조회는 404.
#[test]
fn side_get_route_rejects_unknown_session() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let response = send_get(&fixture.addr, "/sessions/ghost/side");

    assert_eq!(response.status, 404);
}

/// 왕복: 빈 문장의 사이드 전송은 400.
#[test]
fn side_post_route_rejects_empty_text() {
    let ws = workspace();
    snap_core::session::create_session_file(ws.dir(), "s1").expect("create session");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let post = send_post(&fixture.addr, "/sessions/s1/side", r#"{"text":"  "}"#);

    assert_eq!(post.status, 400);
}

/// 왕복: 토큰 없는 사이드 요청은 401.
#[test]
fn side_route_without_token_is_unauthorized() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let status = send_status(&fixture.addr, "/sessions/s1/side", Some("Bearer wrong"));

    assert_eq!(status, 401);
}

/// GET 요청을 보내고 상태 코드와 본문을 받음.
#[allow(clippy::expect_used)]
fn send_get(addr: &str, path: &str) -> GetResponse {
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(format!("http://{addr}{path}"))
        .header("Authorization", format!("Bearer {TOKEN}"))
        .send()
        .expect("send request");
    let status = response.status().as_u16();
    let text = response.text().expect("read response");
    GetResponse {
        status,
        body: serde_json::from_str(&text).unwrap_or_default(),
    }
}

/// POST 요청을 보내고 상태 코드와 본문을 받음.
#[allow(clippy::expect_used)]
fn send_post(addr: &str, path: &str, body: &str) -> GetResponse {
    let client = reqwest::blocking::Client::new();
    let response = client
        .post(format!("http://{addr}{path}"))
        .header("Authorization", format!("Bearer {TOKEN}"))
        .body(body.to_owned())
        .send()
        .expect("send request");
    let status = response.status().as_u16();
    let text = response.text().expect("read response");
    GetResponse {
        status,
        body: serde_json::from_str(&text).unwrap_or_default(),
    }
}

/// GET 요청의 상태 코드만.
#[allow(clippy::expect_used)]
fn send_status(addr: &str, path: &str, token: Option<&str>) -> u16 {
    let client = reqwest::blocking::Client::new();
    let mut request = client.get(format!("http://{addr}{path}"));
    if let Some(token) = token {
        request = request.header("Authorization", token);
    }
    let response = request.send().expect("send request");
    response.status().as_u16()
}

/// GET 응답. 상태 코드와 본문 json.
struct GetResponse {
    /// HTTP 상태 코드.
    status: u16,

    /// 본문 json.
    body: serde_json::Value,
}
