//! interrupt 라우트 시험. 가드 거부·표시 설치·상태 저장·세션 유지 확인.

use std::sync::Arc;

use snap_core::config::SecretString;
use snap_core::server::session::InterruptBoard;
use snap_core::server::session::interrupt_route;
use snap_core::server::session::interrupt_types::InterruptContext;
use snap_core::server::session::interrupt_types::InterruptRejection;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::live_contract::LiveEvent;
use snap_core::session::create_session_file;
use snap_core::session::interrupt_mark::interrupt_mark_in;

use crate::workspace::workspace;

const TOKEN: &str = "interrupt-route-token";

fn context<'a>(
    token: &'a SecretString,
    interrupts: &'a InterruptBoard,
    live: &'a Arc<LiveBoard>,
) -> InterruptContext<'a> {
    InterruptContext {
        token,
        interrupts,
        live,
    }
}

/// 시험용 토큰 값.
fn token() -> SecretString {
    SecretString::new(TOKEN.to_owned())
}

/// 토큰 없음: 401 거부(표시를 세우지 않음).
#[test]
fn interrupt_without_header_is_auth_rejected() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let interrupts = InterruptBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = interrupt_route(
        &context(&token(), &interrupts, &live),
        None,
        "sess-1",
        ws.dir(),
    );

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(InterruptRejection::AuthRejected));
    assert!(!interrupts.halted_of("sess-1"));
}

/// 없는 세션: 404 지목 거부.
#[test]
fn interrupt_of_missing_session_is_not_found() {
    let ws = workspace();
    let interrupts = InterruptBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = interrupt_route(
        &context(&token(), &interrupts, &live),
        Some("Bearer interrupt-route-token"),
        "no-such",
        ws.dir(),
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(InterruptRejection::NotFound));
    assert!(!interrupts.halted_of("no-such"));
}

/// 정상 요청: 멈춤 표시·상태 저장 파일·실시간 멈춤 이벤트가 남고 세션은 유지됨.
#[test]
fn interrupt_stops_run_and_stores_halt_point() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let interrupts = InterruptBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = interrupt_route(
        &context(&token(), &interrupts, &live),
        Some("Bearer interrupt-route-token"),
        "sess-1",
        ws.dir(),
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(outcome.rejection, None);
    assert!(
        interrupts.halted_of("sess-1"),
        "interrupt mark is set for the session"
    );
    assert!(
        interrupt_mark_in(ws.dir(), "sess-1").exists(),
        "halt point file is stored"
    );
    assert_eq!(
        live.snapshot("sess-1"),
        vec![LiveEvent::TurnInterrupted],
        "a turn_interrupted event is pushed"
    );
    // 세션 파일은 그대로 남아야 함(세션 종료가 아님).
    assert!(
        snap_core::session::resume_session(ws.dir(), "sess-1").is_ok(),
        "session file still readable after interrupt"
    );
}

/// 이미 멈춘 세션에 다시 보내도 같은 결과를 내야 함.
#[test]
fn interrupt_again_keeps_halt_point() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let interrupts = InterruptBoard::new();
    let live = Arc::new(LiveBoard::new());

    for _ in 0..2 {
        let outcome = interrupt_route(
            &context(&token(), &interrupts, &live),
            Some("Bearer interrupt-route-token"),
            "sess-1",
            ws.dir(),
        );
        assert_eq!(outcome.status, 200);
    }

    assert!(interrupts.halted_of("sess-1"));
    assert!(interrupt_mark_in(ws.dir(), "sess-1").exists());
}
