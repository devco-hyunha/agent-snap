//! 승인 결정·대기 라우트 왕복·거부 시험. 결정 확정과 대기 목록이 라우트를 통과함.

use std::sync::Arc;
use std::time::Duration;

use snap_core::config::SecretString;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::approval::routes::decision_route;
use snap_core::server::approval::routes::waiting_route;
use snap_core::server::approval::types::ApprovalContext;
use snap_core::server::approval::types::ApprovalRejection;
use snap_core::tools::Approval;

const TOKEN: &str = "approval-route-token";
const DEADLINE: Duration = Duration::from_secs(60);

fn context() -> ApprovalContext {
    ApprovalContext {
        token: SecretString::new(TOKEN.to_owned()),
        board: Arc::new(ApprovalBoard::new()),
    }
}

/// 대기 건 등록에 쓰는 세션 ID. 결정 라우트는 세션을 보지 않으므로 한 값으로 둔다.
const SESSION_ID: &str = "sess-approval-routes";

#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn register(context: &ApprovalContext, description: &str) -> String {
    context
        .board
        .try_register(SESSION_ID, description, DEADLINE)
        .expect("register succeeds")
}

#[test]
fn decision_route_settles_waiting_request() {
    let context = context();
    let key = register(&context, "확인 요청");

    let outcome = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &key,
        r#"{"decision": "allow"}"#,
    );

    assert_eq!(outcome.status, 200);
    assert!(outcome.rejection.is_none());
    assert_eq!(
        context.board.state_of(&key),
        Some(snap_core::server::approval::entry::EntryState::Decided(
            Approval::Approved
        ))
    );
}

#[test]
fn decision_route_reports_decision_event() {
    let context = context();
    let key = register(&context, "확인 요청");

    let outcome = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &key,
        r#"{"decision": "deny"}"#,
    );

    assert_eq!(outcome.events.len(), 1);
    let event = &outcome.events[0];
    assert_eq!(event.event, "decision");
    assert_eq!(event.id, 1);
    let body: serde_json::Value = serde_json::from_str(&event.data).expect("data is json");
    assert_eq!(body["key"], key);
    assert_eq!(body["state"], "decided");
    assert_eq!(body["approved"], false);
}

#[test]
fn decision_route_deny_rejects_request() {
    let context = context();
    let key = register(&context, "확인 요청");

    let _ = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &key,
        r#"{"decision": "deny"}"#,
    );

    assert_eq!(
        context.board.state_of(&key),
        Some(snap_core::server::approval::entry::EntryState::Decided(
            Approval::Rejected
        ))
    );
}

#[test]
fn decision_route_without_header_is_unauthorized() {
    let context = context();
    let key = register(&context, "확인 요청");

    let outcome = decision_route(&context, None, &key, r#"{"decision": "allow"}"#);

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::AuthRejected));
    assert!(outcome.events.is_empty(), "거부 응답에는 이벤트가 없음");
    // 가드가 먼저이므로 대기 건은 그대로 대기 중.
    assert!(context.board.state_of(&key).is_some());
}

#[test]
fn decision_route_with_wrong_token_is_unauthorized() {
    let context = context();
    let key = register(&context, "확인 요청");

    let outcome = decision_route(
        &context,
        Some("Bearer wrong"),
        &key,
        r#"{"decision": "allow"}"#,
    );

    assert_eq!(outcome.status, 401);
}

#[test]
fn decision_route_with_bad_body_is_body_rejected() {
    let context = context();
    let key = register(&context, "확인 요청");

    let outcome = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &key,
        "not-json",
    );

    assert_eq!(outcome.status, 400);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::BodyRejected));
}

#[test]
fn decision_route_with_unknown_key_is_not_found() {
    let context = context();

    let outcome = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        "no-such-key",
        r#"{"decision": "allow"}"#,
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::NotFound));
}

#[test]
fn decision_route_twice_is_conflict_with_first_result() {
    let context = context();
    let key = register(&context, "확인 요청");
    let _ = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &key,
        r#"{"decision": "allow"}"#,
    );

    let outcome = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &key,
        r#"{"decision": "deny"}"#,
    );

    assert_eq!(outcome.status, 409);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::AlreadyDecided));
    // 먼저 확정된 결과를 알림에 실어 보냄.
    assert_eq!(outcome.events.len(), 1);
    let body: serde_json::Value = serde_json::from_str(&outcome.events[0].data).expect("json");
    assert_eq!(body["approved"], true);
}

#[test]
fn waiting_route_lists_pending_requests() {
    let context = context();
    let first = register(&context, "첫 번째");
    let second = register(&context, "두 번째");
    let _ = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &first,
        r#"{"decision": "allow"}"#,
    );

    let outcome = waiting_route(&context, Some("Bearer approval-route-token"));

    assert_eq!(outcome.status, 200);
    assert_eq!(outcome.events.len(), 1, "대기 중 건 하나만 통보");
    let event = &outcome.events[0];
    assert_eq!(event.event, "approval");
    let body: serde_json::Value = serde_json::from_str(&event.data).expect("data is json");
    assert_eq!(body["key"], second);
    assert_eq!(body["description"], "두 번째");
    assert_eq!(body["state"], "pending");
}

#[test]
fn waiting_route_without_header_is_unauthorized() {
    let context = context();

    let outcome = waiting_route(&context, None);

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::AuthRejected));
}

#[test]
fn waiting_route_with_empty_board_has_no_events() {
    let context = context();

    let outcome = waiting_route(&context, Some("Bearer approval-route-token"));

    assert_eq!(outcome.status, 200);
    assert!(outcome.events.is_empty());
}

#[test]
fn decision_route_numbers_events_from_start_index() {
    // 포맷터가 순서대로 번호를 매김. 라우트는 건당 하나씩 보냄.
    let context = context();
    let key = register(&context, "확인 요청");

    let outcome = decision_route(
        &context,
        Some("Bearer approval-route-token"),
        &key,
        r#"{"decision": "allow"}"#,
    );

    assert_eq!(outcome.events[0].id, 1);
}
