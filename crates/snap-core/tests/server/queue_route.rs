//! 중간 지시 큐 라우트 시험. 쌓임·거부 4종·큐 초과 거부 이벤트·수정·취소 확인.

use std::sync::Arc;

use snap_core::config::SecretString;
use snap_core::server::session::QueueBoard;
use snap_core::server::session::queue_delete_route;
use snap_core::server::session::queue_route;
use snap_core::server::session::queue_types::QueueContext;
use snap_core::server::session::queue_types::QueueRejection;
use snap_core::server::session::queue_update_route;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::live_contract::LiveEvent;
use snap_core::session::create_session_file;

use crate::workspace::workspace;

const TOKEN: &str = "queue-route-token";

/// 깊이 한도 시험에 쓰는 값.
const DEPTH: usize = 5;

fn context<'a>(
    token: &'a SecretString,
    queues: &'a QueueBoard,
    live: &'a Arc<LiveBoard>,
) -> QueueContext<'a> {
    QueueContext {
        token,
        queues,
        live,
        depth: DEPTH,
    }
}

/// 시험용 토큰 값.
fn token() -> SecretString {
    SecretString::new(TOKEN.to_owned())
}

/// 정상 요청: 지시가 큐에 쌓이고 실시간 쌓임 이벤트가 감.
#[test]
fn queue_route_stores_message_and_pushes_event() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "중간 지시"}"#,
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(outcome.rejection, None);
    assert_eq!(queues.depth_of("sess-1"), 1, "지시가 큐에 쌓임");
    assert_eq!(
        live.snapshot("sess-1"),
        vec![LiveEvent::MessageQueued],
        "message_queued event is pushed"
    );
}

/// 토큰 없음: 401 거부(쌓지 않음).
#[test]
fn queue_without_header_is_auth_rejected() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        None,
        "sess-1",
        ws.dir(),
        r#"{"message": "중간 지시"}"#,
    );

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(QueueRejection::AuthRejected));
    assert_eq!(queues.depth_of("sess-1"), 0, "거부되면 쌓지 않음");
}

/// 없는 세션: 404 지목 거부.
#[test]
fn queue_of_missing_session_is_not_found() {
    let ws = workspace();
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "no-such",
        ws.dir(),
        r#"{"message": "중간 지시"}"#,
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(QueueRejection::NotFound));
}

/// 새 세션 경로도 한도 검사를 같은 정본(`check_scope`)으로 탄다. 없는 세션은 404에서 끝남.
#[test]
fn queue_of_uncreated_session_is_refused_before_depth_check() {
    let ws = workspace();
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    // 없는 세션에 한도를 넘게 보내도 거부 이유와 상태가 지목 거부로 나온다.
    for _ in 0..DEPTH {
        let outcome = queue_route(
            &context(&token(), &queues, &live),
            Some("Bearer queue-route-token"),
            "brand-new",
            ws.dir(),
            r#"{"message": "중간 지시"}"#,
        );
        assert_eq!(outcome.status, 404, "지목 거부로 끝남");
        assert_eq!(outcome.rejection, Some(QueueRejection::NotFound));
    }

    assert_eq!(
        queues.depth_of("brand-new"),
        0,
        "지목 거부된 지시는 큐에 쌓이지 않음"
    );
}

/// 경로 탈출 지목은 한도 검사를 타지 않고 범위 거부로 끝남.
#[test]
fn queue_of_traversal_id_is_scope_rejected() {
    let ws = workspace();
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "../other/sess",
        ws.dir(),
        r#"{"message": "중간 지시"}"#,
    );

    assert_eq!(outcome.status, 403, "범위 거부");
    assert_eq!(outcome.rejection, Some(QueueRejection::ScopeRejected));
    assert_eq!(queues.depth_of("../other/sess"), 0, "쌓지 않음");
}

/// 본문이 잘못되면 400 거부.
#[test]
fn queue_with_bad_body_is_body_rejected() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        "not-json",
    );

    assert_eq!(outcome.status, 400);
    assert_eq!(outcome.rejection, Some(QueueRejection::BodyRejected));
    assert_eq!(queues.depth_of("sess-1"), 0, "본문 거부는 쌓지 않음");
}

/// 지시 문장이 비면 400 거부.
#[test]
fn queue_with_empty_message_is_body_rejected() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "   "}"#,
    );

    assert_eq!(outcome.status, 400);
    assert_eq!(outcome.rejection, Some(QueueRejection::BodyRejected));
}

/// 큐가 가득 차면 503 거부와 실시간 거부 이벤트가 감.
#[test]
fn queue_beyond_depth_is_rejected_with_event() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());
    for index in 0..DEPTH {
        let outcome = queue_route(
            &context(&token(), &queues, &live),
            Some("Bearer queue-route-token"),
            "sess-1",
            ws.dir(),
            &format!(r#"{{"message": "지시 {index}"}}"#),
        );
        assert_eq!(outcome.status, 200, "한도 안은 쌓임");
    }

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "한도 초과"}"#,
    );

    assert_eq!(outcome.status, 503);
    assert_eq!(outcome.rejection, Some(QueueRejection::QueueFull));
    assert_eq!(
        queues.depth_of("sess-1"),
        DEPTH,
        "거부된 지시는 쌓이지 않음"
    );
    assert!(
        live.snapshot("sess-1").iter().any(|event| matches!(
            event,
            LiveEvent::MessageRejected { reason } if !reason.is_empty()
        )),
        "message_rejected event with a reason is pushed"
    );
}

/// 큐 초과 거부 시 결과에 이유 문구가 실림.
#[test]
fn queue_full_outcome_carries_a_reason() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());
    for index in 0..DEPTH {
        queue_route(
            &context(&token(), &queues, &live),
            Some("Bearer queue-route-token"),
            "sess-1",
            ws.dir(),
            &format!(r#"{{"message": "지시 {index}"}}"#),
        );
    }

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "한도 초과"}"#,
    );

    let reason = outcome.reason.expect("queue full carries a reason");
    assert!(!reason.is_empty(), "reason text is present");
    assert!(
        reason.contains("큐"),
        "reason speaks of the queue: {reason}"
    );
}

/// 정상 쌓기는 이유가 없음(거부만 이유를 싣음).
#[test]
fn queued_outcome_carries_no_reason() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());

    let outcome = queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "중간 지시"}"#,
    );

    assert_eq!(outcome.reason, None, "쌓인 지시에는 이유 없음");
}

/// 큐 지시 수정 성공: 해당 인덱스 지시가 바뀌고 200이 돌아옴.
#[test]
fn queue_update_route_replaces_message() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());
    queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "원본 지시"}"#,
    );

    let outcome = queue_update_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        0,
        ws.dir(),
        r#"{"message": "수정 지시"}"#,
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(
        queues.drain("sess-1"),
        vec!["수정 지시"],
        "인덱스 지시가 수정됨"
    );
}

/// 없는 인덱스 수정: 404 지목 거부.
#[test]
fn queue_update_beyond_index_is_not_found() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());
    queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "원본 지시"}"#,
    );

    let outcome = queue_update_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        5,
        ws.dir(),
        r#"{"message": "수정 지시"}"#,
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(QueueRejection::NotFound));
    assert_eq!(queues.depth_of("sess-1"), 1, "거부되면 큐는 그대로");
}

/// 큐 지시 취소 성공: 해당 인덱스 지시가 빠지고 200이 돌아옴.
#[test]
fn queue_delete_route_removes_message() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());
    for message in ["첫째 지시", "둘째 지시"] {
        queue_route(
            &context(&token(), &queues, &live),
            Some("Bearer queue-route-token"),
            "sess-1",
            ws.dir(),
            &format!(r#"{{"message": "{message}"}}"#),
        );
    }

    let outcome = queue_delete_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        1,
        ws.dir(),
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(
        queues.drain("sess-1"),
        vec!["첫째 지시"],
        "취소된 인덱스만 빠짐"
    );
}

/// 없는 인덱스 취소: 404 지목 거부.
#[test]
fn queue_delete_beyond_index_is_not_found() {
    let ws = workspace();
    create_session_file(ws.dir(), "sess-1").expect("session file created");
    let queues = QueueBoard::new();
    let live = Arc::new(LiveBoard::new());
    queue_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        ws.dir(),
        r#"{"message": "첫째 지시"}"#,
    );

    let outcome = queue_delete_route(
        &context(&token(), &queues, &live),
        Some("Bearer queue-route-token"),
        "sess-1",
        5,
        ws.dir(),
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(QueueRejection::NotFound));
    assert_eq!(queues.depth_of("sess-1"), 1, "거부되면 큐는 그대로");
}
