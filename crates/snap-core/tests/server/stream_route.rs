//! 스트리밍 표시 라우트 왕복·거부 시험. 이어 간 세션 출력이 델타 표시로 되돌아옴.

use snap_core::config::SecretString;
use snap_core::server::session::rejection::Rejection;
use snap_core::server::stream::routes::stream_route;
use snap_core::server::stream::types::StreamContext;
use snap_core::session::append_turn;

use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "stream-route-token";

fn context() -> StreamContext {
    StreamContext {
        token: SecretString::new(TOKEN.to_owned()),
    }
}

#[test]
fn stream_route_returns_delta_events_of_turn_output() {
    let workspace = workspace();
    append_turn(
        workspace.dir(),
        "sess-1",
        &turn(1, "질문", "첫 줄\n둘째 줄"),
    )
    .expect("append succeeds");

    let outcome = stream_route(
        &context(),
        Some("Bearer stream-route-token"),
        "sess-1",
        workspace.dir(),
    );

    assert_eq!(outcome.status, 200);
    assert!(outcome.rejection.is_none());
    let deltas: Vec<_> = outcome
        .events
        .iter()
        .filter(|event| event.event == "delta")
        .collect();
    assert_eq!(deltas.len(), 2);
    assert_eq!(deltas[0].data, "첫 줄");
    assert_eq!(deltas[1].data, "둘째 줄");
}

#[test]
fn stream_route_ends_with_end_event() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");

    let outcome = stream_route(
        &context(),
        Some("Bearer stream-route-token"),
        "sess-1",
        workspace.dir(),
    );

    let last = outcome.events.last().expect("events exist");
    assert_eq!(last.event, "end");
}

#[test]
fn stream_route_of_missing_session_is_not_found() {
    let workspace = workspace();

    let outcome = stream_route(
        &context(),
        Some("Bearer stream-route-token"),
        "sess-empty",
        workspace.dir(),
    );

    // 지목 가드가 세션 없음을 거부하므로 404가 먼저다.
    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(Rejection::NotFound));
}

#[test]
fn stream_route_rejects_without_header() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");

    let outcome = stream_route(&context(), None, "sess-1", workspace.dir());

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(Rejection::AuthRejected));
    assert!(outcome.events.is_empty(), "rejected stream has no events");
}

#[test]
fn stream_route_rejects_wrong_token() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");

    let outcome = stream_route(&context(), Some("Bearer wrong"), "sess-1", workspace.dir());

    assert_eq!(outcome.status, 401);
}

#[test]
fn stream_route_of_other_project_session_is_not_found() {
    let other = workspace();
    append_turn(other.dir(), "sess-x", &turn(1, "질문", "답변")).expect("append succeeds");
    let current = workspace();

    // 다른 프로젝트 세션 ID는 여기에서 지목할 수 없다(결정 69 계승).
    let outcome = stream_route(
        &context(),
        Some("Bearer stream-route-token"),
        "sess-x",
        current.dir(),
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(Rejection::NotFound));
}
