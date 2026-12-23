//! 실시간 세션 스트림 서식 시험. 쌓인 이벤트가 클라이언트 계약대로 나가는지 확인.
//! 확인 항목: 이벤트 이름 5종, `after` 번호 순서 증가, `data`의 세션 ID와 커서 칸.

use snap_core::config::SecretString;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::LiveEvent;
use snap_core::server::stream::live_routes::live_stream_route;
use snap_core::server::stream::types::LiveContext;
use snap_core::session::create_session_file;

use crate::workspace::workspace;

const TOKEN: &str = "live-format-token";

/// 세션에 쌓인 이벤트를 스트림으로 돌려받음.
#[allow(clippy::expect_used)]
fn outcome_of(events: &[LiveEvent], session_id: &str) -> (Vec<String>, Vec<u64>, Vec<String>) {
    let workspace = workspace();
    create_session_file(workspace.dir(), session_id).expect("session file created");
    let board = LiveBoard::new();
    for event in events {
        board.push(session_id, event.clone());
    }
    let outcome = live_stream_route(
        &LiveContext {
            token: &SecretString::new(TOKEN.to_owned()),
            board: &board,
        },
        Some("Bearer live-format-token"),
        None,
        session_id,
        workspace.dir(),
    );
    let names: Vec<String> = outcome
        .events
        .iter()
        .map(|event| event.event.to_owned())
        .collect();
    let ids: Vec<u64> = outcome.events.iter().map(|event| event.id).collect();
    let data: Vec<String> = outcome
        .events
        .iter()
        .map(|event| event.data.clone())
        .collect();
    (names, ids, data)
}

fn approval_request() -> LiveEvent {
    LiveEvent::ApprovalRequest {
        key: "key-1".to_owned(),
        description: "명령 실행".to_owned(),
    }
}

/// 이벤트 5종이 쌓인 순서대로 이벤트 이름으로 옴.
#[test]
fn live_stream_keeps_event_names_in_order() {
    let (names, _, _) = outcome_of(
        &[
            LiveEvent::AssistantText {
                text: "가".to_owned(),
            },
            LiveEvent::ToolCall {
                name: "run_command".to_owned(),
            },
            LiveEvent::ToolResult {
                name: "run_command".to_owned(),
            },
            approval_request(),
            LiveEvent::SessionEnd,
        ],
        "sess-live",
    );

    assert_eq!(
        names,
        vec![
            "assistant_text",
            "tool_call",
            "tool_result",
            "approval_request",
            "session_end"
        ],
        "five event kinds arrive in the order they were pushed"
    );
}

/// `after` 번호가 1부터 순서대로 증가함(재연결 기준).
#[test]
fn live_stream_numbers_events_from_one() {
    let (_, ids, _) = outcome_of(
        &[
            LiveEvent::AssistantText {
                text: "가".to_owned(),
            },
            LiveEvent::AssistantText {
                text: "나".to_owned(),
            },
            LiveEvent::SessionEnd,
        ],
        "sess-live",
    );

    assert_eq!(ids, vec![1, 2, 3], "after numbers increase by one");
}

/// `data`에 세션 ID와 `after` 번호가 json으로 실림.
#[test]
fn live_stream_data_carries_session_and_cursor() {
    let (names, _, data) = outcome_of(
        &[LiveEvent::AssistantText {
            text: "가".to_owned(),
        }],
        "sess-live",
    );

    let payload: serde_json::Value = serde_json::from_str(&data[0]).expect("data is json");
    assert_eq!(payload["after"], 1, "cursor number is carried");
    assert_eq!(payload["session_id"], "sess-live", "session id is carried");
    assert_eq!(payload["text"], "가", "delta text is carried");
    assert_eq!(names[0], "assistant_text", "event name is assistant_text");
}

/// 승인 요청 이벤트에 열쇠와 설명이 실림.
#[test]
fn live_stream_approval_carries_key_and_description() {
    let (_, _, data) = outcome_of(&[approval_request()], "sess-live");

    let payload: serde_json::Value = serde_json::from_str(&data[0]).expect("data is json");
    assert_eq!(payload["key"], "key-1", "approval key is carried");
    assert_eq!(
        payload["description"], "명령 실행",
        "approval description is carried"
    );
}

/// 큐 초과 거부 이벤트에 이유 문구가 실림.
#[test]
fn live_stream_queue_rejection_carries_reason() {
    let (names, _, data) = outcome_of(
        &[LiveEvent::MessageRejected {
            reason: "큐가 가득 찼습니다".to_owned(),
        }],
        "sess-live",
    );

    let payload: serde_json::Value = serde_json::from_str(&data[0]).expect("data is json");
    assert_eq!(
        names[0], "message_rejected",
        "event name is message_rejected"
    );
    assert_eq!(payload["queued"], false, "queued is false on rejection");
    assert_eq!(
        payload["reason"], "큐가 가득 찼습니다",
        "rejection reason is carried"
    );
}

/// 큐 쌓임 이벤트가 쌓인 순서대로 이벤트 이름으로 옴.
#[test]
fn live_stream_message_queued_keeps_its_name() {
    let (names, _, data) = outcome_of(
        &[LiveEvent::MessageQueued, LiveEvent::SessionEnd],
        "sess-live",
    );

    assert_eq!(names[0], "message_queued", "event name is message_queued");
    let payload: serde_json::Value = serde_json::from_str(&data[0]).expect("data is json");
    assert_eq!(payload["queued"], true, "queued is true on acceptance");
}

/// 감시 감지 이벤트에 범주와 규칙이 실림(기존 이벤트 형식은 그대로 두고 종류만 더함).
#[test]
fn live_stream_monitor_detection_carries_category_and_rule() {
    let (names, _, data) = outcome_of(
        &[LiveEvent::MonitorDetected {
            category: "language-mix".to_owned(),
            rule: "language-mix".to_owned(),
        }],
        "sess-live",
    );

    let payload: serde_json::Value = serde_json::from_str(&data[0]).expect("data is json");
    assert_eq!(
        names[0], "monitor_detected",
        "event name is monitor_detected"
    );
    assert_eq!(
        payload["category"], "language-mix",
        "detected category is carried"
    );
    assert_eq!(payload["rule"], "language-mix", "detected rule is carried");
    assert_eq!(payload["after"], 1, "the session cursor still applies");
    assert_eq!(
        payload["session_id"], "sess-live",
        "the session id still applies"
    );
}

/// 세션 종료를 마지막에 보냄.
#[test]
fn live_stream_ends_with_session_end() {
    let (names, _, _) = outcome_of(
        &[
            LiveEvent::AssistantText {
                text: "가".to_owned(),
            },
            LiveEvent::SessionEnd,
        ],
        "sess-live",
    );

    assert_eq!(
        names.last().map(String::as_str),
        Some("session_end"),
        "session end is the last event"
    );
}
