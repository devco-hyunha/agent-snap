//! 세션 단위 승인 회신 라우트 시험. 승인·거부 회신과 세션 범위, 거부 4종을 확인.
//! 다른 세션의 건이 결정되지 않는지가 이 파일의 핵심 확인이다.

use std::sync::Arc;
use std::time::Duration;

use snap_core::config::SecretString;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::approval::entry::EntryState;
use snap_core::server::approval::routes::session_approval_route;
use snap_core::server::approval::types::ApprovalRejection;
use snap_core::server::approval::types::ReplyContext;
use snap_core::session::create_session_file;
use snap_core::tools::Approval;

use crate::workspace::workspace;

const TOKEN: &str = "session-approval-token";
const DEADLINE: Duration = Duration::from_secs(60);
const ALLOW: &str = r#"{"decision": "allow"}"#;
const DENY: &str = r#"{"decision": "deny"}"#;

/// 회신 문맥. 세션 ID는 경로나 본문에 따라 호출부가 따로 넘김.
struct Materials {
    /// 대기 목록 창구.
    board: Arc<ApprovalBoard>,

    /// 기대 토큰.
    token: SecretString,
}

fn materials() -> Materials {
    Materials {
        board: Arc::new(ApprovalBoard::new()),
        token: SecretString::new(TOKEN.to_owned()),
    }
}

fn context<'a>(materials: &'a Materials, project_dir: &'a std::path::Path) -> ReplyContext<'a> {
    ReplyContext {
        token: &materials.token,
        board: &materials.board,
        project_dir,
    }
}

/// 세션 파일을 만들어 회신 대상 세션을 준비함.
#[allow(clippy::expect_used)]
fn session_dir(dir: &std::path::Path, session_id: &str) {
    create_session_file(dir, session_id).expect("session file created");
}

/// 허용 회신: 그 세션의 대기 중 건이 승인 확정되고 결정 통보가 옴.
#[test]
fn session_approval_allows_its_own_waiting_request() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    let materials = materials();
    let key = materials
        .board
        .try_register("sess-1", "파일 쓰기 확인", DEADLINE)
        .expect("register succeeds");

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "sess-1",
        ws.dir(),
        ALLOW,
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(outcome.rejection, None);
    assert_eq!(
        materials.board.state_of(&key),
        Some(EntryState::Decided(Approval::Approved))
    );
    assert_eq!(outcome.events.len(), 1, "결정 통보 이벤트 하나");
    assert_eq!(outcome.events[0].event, "decision");
    let body: serde_json::Value =
        serde_json::from_str(&outcome.events[0].data).expect("event data is json");
    assert_eq!(body["key"], key);
    assert_eq!(body["approved"], true);
}

/// 거부 회신: 그 세션의 대기 중 건이 거부 확정되고 알림에 거부 결과가 실림.
#[test]
fn session_approval_denies_its_own_waiting_request() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    let materials = materials();
    let key = materials
        .board
        .try_register("sess-1", "명령 실행 확인", DEADLINE)
        .expect("register succeeds");

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "sess-1",
        ws.dir(),
        DENY,
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(
        materials.board.state_of(&key),
        Some(EntryState::Decided(Approval::Rejected))
    );
    let body: serde_json::Value =
        serde_json::from_str(&outcome.events[0].data).expect("event data is json");
    assert_eq!(body["approved"], false);
}

/// 세션 범위: 다른 세션의 대기 건은 결정되지 않고, 자기 세션 건만 결정됨.
#[test]
fn session_approval_never_decides_another_session_request() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    session_dir(ws.dir(), "sess-2");
    let materials = materials();
    let other_key = materials
        .board
        .try_register("sess-1", "다른 세션의 확인 요청", DEADLINE)
        .expect("register other session request");
    let own_key = materials
        .board
        .try_register("sess-2", "자기 세션의 확인 요청", DEADLINE)
        .expect("register own session request");

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "sess-2",
        ws.dir(),
        ALLOW,
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(
        materials.board.state_of(&other_key),
        Some(EntryState::Waiting),
        "다른 세션의 건은 대기 중으로 남아야 함"
    );
    assert_eq!(
        materials.board.state_of(&own_key),
        Some(EntryState::Decided(Approval::Approved)),
        "자기 세션의 건만 결정되어야 함"
    );
}

/// 세션 범위: 그 세션에 대기 건이 없으면 404로 거부하고 다른 세션 건은 그대로 둠.
#[test]
fn session_approval_without_waiting_request_is_not_found() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    session_dir(ws.dir(), "sess-2");
    let materials = materials();
    let other_key = materials
        .board
        .try_register("sess-1", "다른 세션의 확인 요청", DEADLINE)
        .expect("register succeeds");

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "sess-2",
        ws.dir(),
        ALLOW,
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::NotFound));
    assert_eq!(
        materials.board.state_of(&other_key),
        Some(EntryState::Waiting),
        "거부 응답은 다른 세션 건을 건드리지 않음"
    );
    assert!(outcome.events.is_empty(), "거부 응답에는 이벤트가 없음");
}

/// 거부 1종: 토큰 없음은 401.
#[test]
fn session_approval_without_header_is_auth_rejected() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    let materials = materials();
    materials
        .board
        .try_register("sess-1", "확인 요청", DEADLINE)
        .expect("register succeeds");

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        None,
        "sess-1",
        ws.dir(),
        ALLOW,
    );

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::AuthRejected));
}

/// 거부 2종: 없는 세션은 404.
#[test]
fn session_approval_of_missing_session_is_not_found() {
    let ws = workspace();
    let materials = materials();

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "no-such",
        ws.dir(),
        ALLOW,
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::NotFound));
}

/// 거부 3종: 범위 밖 세션 ID는 403.
#[test]
fn session_approval_with_traversal_id_is_scope_rejected() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    let materials = materials();

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "../sess-1",
        ws.dir(),
        ALLOW,
    );

    assert_eq!(outcome.status, 403);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::ScopeRejected));
}

/// 거부 4종: 본문이 잘못되면 400.
#[test]
fn session_approval_with_bad_body_is_body_rejected() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    let materials = materials();
    materials
        .board
        .try_register("sess-1", "확인 요청", DEADLINE)
        .expect("register succeeds");

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "sess-1",
        ws.dir(),
        "not-json",
    );

    assert_eq!(outcome.status, 400);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::BodyRejected));
}

/// 거부 5종: 이미 결정한 건에 다시 보내면 409와 먼저 확정된 결과.
#[test]
fn session_approval_twice_reports_conflict_with_first_result() {
    let ws = workspace();
    session_dir(ws.dir(), "sess-1");
    let materials = materials();
    let key = materials
        .board
        .try_register("sess-1", "확인 요청", DEADLINE)
        .expect("register succeeds");
    materials
        .board
        .decide(&key, Approval::Approved)
        .expect("first decide succeeds");

    let outcome = session_approval_route(
        &context(&materials, ws.dir()),
        Some("Bearer session-approval-token"),
        "sess-1",
        ws.dir(),
        DENY,
    );

    assert_eq!(outcome.status, 409);
    assert_eq!(outcome.rejection, Some(ApprovalRejection::AlreadyDecided));
    let body: serde_json::Value =
        serde_json::from_str(&outcome.events[0].data).expect("event data is json");
    assert_eq!(body["approved"], true, "먼저 확정된 결과가 그대로 실림");
}
