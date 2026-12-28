//! 승인 결정 실패 응답 시 라이브 이벤트 미발행 검증 시험.

use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::stream::live_contract::LiveEvent;
use snap_core::session::append_turn;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "approval-guard-token";
const SESSION_ID: &str = "sess-live-guard";

/// 열쇠 결정 API: 401·400·409 실패 시 라이브 보드에 이벤트 미추가.
#[test]
fn decision_handler_skips_live_event_on_failures() {
    let ws = workspace();
    append_turn(ws.dir(), SESSION_ID, &turn(1, "질문", "답변")).expect("append turn");
    let board = Arc::new(ApprovalBoard::new());
    let key = board
        .try_register(SESSION_ID, "명령 확인", Duration::from_secs(60))
        .expect("register approval");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &board,
    );
    let path = format!("/approval/{key}/decision");

    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"decision":"allow"}"#,
            Some("Bearer wrong")
        ),
        401
    );
    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"bad":true}"#,
            Some(&bearer(TOKEN))
        ),
        400
    );
    assert!(fixture.live.snapshot(SESSION_ID).is_empty());

    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"decision":"allow"}"#,
            Some(&bearer(TOKEN))
        ),
        200
    );
    assert_eq!(count_decisions(&fixture.live.snapshot(SESSION_ID)), 1);

    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"decision":"deny"}"#,
            Some(&bearer(TOKEN))
        ),
        409
    );
    assert_eq!(count_decisions(&fixture.live.snapshot(SESSION_ID)), 1);
}

/// 세션 회신 API: 401·400·409 실패 시 라이브 보드에 이벤트 미추가.
#[test]
fn session_approval_handler_skips_live_event_on_failures() {
    let ws = workspace();
    append_turn(ws.dir(), SESSION_ID, &turn(1, "질문", "답변")).expect("append turn");
    let board = Arc::new(ApprovalBoard::new());
    let _key = board
        .try_register(SESSION_ID, "쓰기 확인", Duration::from_secs(60))
        .expect("register approval");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &board,
    );
    let path = format!("/sessions/{SESSION_ID}/approval");

    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"decision":"allow"}"#,
            Some("Bearer wrong")
        ),
        401
    );
    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"bad":true}"#,
            Some(&bearer(TOKEN))
        ),
        400
    );
    assert!(fixture.live.snapshot(SESSION_ID).is_empty());

    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"decision":"allow"}"#,
            Some(&bearer(TOKEN))
        ),
        200
    );
    assert_eq!(count_decisions(&fixture.live.snapshot(SESSION_ID)), 1);

    assert_eq!(
        post_status(
            &fixture.addr,
            &path,
            r#"{"decision":"deny"}"#,
            Some(&bearer(TOKEN))
        ),
        409
    );
    assert_eq!(count_decisions(&fixture.live.snapshot(SESSION_ID)), 1);
}

/// 이벤트 목록 안 승인 결정 건수 계산.
fn count_decisions(events: &[LiveEvent]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, LiveEvent::ApprovalDecision { .. }))
        .count()
}

/// POST 요청 전송 후 상태 코드 반환.
#[allow(clippy::expect_used)]
fn post_status(addr: &str, path: &str, body: &str, token: Option<&str>) -> u16 {
    let client = reqwest::blocking::Client::new();
    let mut request = client
        .post(format!("http://{addr}{path}"))
        .body(body.to_owned());
    if let Some(token) = token {
        request = request.header("Authorization", token);
    }
    request.send().expect("send request").status().as_u16()
}

/// Bearer 인증 헤더 값 조립.
fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}
