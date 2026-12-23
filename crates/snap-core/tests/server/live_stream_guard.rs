//! 실시간 세션 스트림 라우트 거부 경로 시험. 토큰 인증·접근 범위 거부만 맡음.

use snap_core::config::SecretString;
use snap_core::server::session::rejection::Rejection;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::live_routes::live_stream_route;
use snap_core::server::stream::types::LiveContext;

use crate::workspace::workspace;

const TOKEN: &str = "live-stream-token";

fn context<'a>(board: &'a LiveBoard, token: &'a SecretString) -> LiveContext<'a> {
    LiveContext { token, board }
}

/// 헤더 없음: 401 거부(이벤트 없이 끝남).
#[test]
fn live_stream_without_header_is_auth_rejected() {
    let workspace = workspace();
    let board = LiveBoard::new();
    let token = SecretString::new(TOKEN.to_owned());

    let outcome = live_stream_route(
        &context(&board, &token),
        None,
        None,
        "sess-1",
        workspace.dir(),
    );

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(Rejection::AuthRejected));
    assert!(outcome.events.is_empty(), "rejected stream has no events");
}

/// 다른 토큰: 401 거부.
#[test]
fn live_stream_with_wrong_token_is_auth_rejected() {
    let workspace = workspace();
    let board = LiveBoard::new();
    let token = SecretString::new(TOKEN.to_owned());

    let outcome = live_stream_route(
        &context(&board, &token),
        Some("Bearer wrong"),
        None,
        "sess-1",
        workspace.dir(),
    );

    assert_eq!(outcome.status, 401);
}

/// 없는 세션: 404 지목 거부.
#[test]
fn live_stream_of_missing_session_is_not_found() {
    let workspace = workspace();
    let board = LiveBoard::new();
    let token = SecretString::new(TOKEN.to_owned());

    let outcome = live_stream_route(
        &context(&board, &token),
        Some("Bearer live-stream-token"),
        None,
        "no-such",
        workspace.dir(),
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(Rejection::NotFound));
}
