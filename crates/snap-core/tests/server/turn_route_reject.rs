//! 턴 실행 라우트 거부 경로 시험. 토큰·본문·지목 거부와 실행 준비 실패를 확인.
//! 실제 모델 실행은 이 시험의 범위가 아니고, 거부 확인까지만 맡음.

use std::sync::Arc;

use snap_core::config::Config;
use snap_core::config::SecretString;
use snap_core::config::config_from_str;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::session::InterruptBoard;
use snap_core::server::session::RouterContext;
use snap_core::server::session::TurnRouteMaterials;
use snap_core::server::session::rejection::Rejection;
use snap_core::server::session::turn_route;
use snap_core::server::stream::LiveBoard;

use crate::workspace::turn;
use crate::workspace::workspace;

use snap_core::session::append_turn;

const TOKEN: &str = "turn-route-token";

fn context() -> RouterContext {
    RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    }
}

/// 빈 설정(모델 목록 없음): 실행 재료 준비에 실패함.
#[allow(clippy::expect_used)]
fn empty_config() -> Config {
    config_from_str("{}", std::path::Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 거부 확인에 쓰는 실행 재료. 설정은 비워 두고 경로만 채움.
fn materials<'a>(
    workspace: &'a crate::workspace::Workspace,
    config: &'a Config,
) -> TurnRouteMaterials<'a> {
    TurnRouteMaterials {
        project_dir: workspace.dir(),
        config,
        config_dir: workspace.dir(),
        live: Arc::new(LiveBoard::new()),
        approval: Arc::new(ApprovalBoard::new()),
        interrupts: Arc::new(InterruptBoard::new()),
        queues: Arc::new(snap_core::server::session::QueueBoard::new()),
    }
}

/// 토큰 없음: 401 거부(본문·지목 확인 전에 끝남).
#[tokio::test]
async fn turn_route_without_header_is_auth_rejected() {
    let ws = workspace();
    let config = empty_config();

    let outcome = turn_route(
        &context(),
        None,
        "sess-1",
        r#"{"prompt":"과제"}"#,
        &materials(&ws, &config),
    )
    .await;

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(Rejection::AuthRejected));
}

/// 빈 과제 문장: 400 본문 거부(토큰은 통과).
#[tokio::test]
async fn turn_route_with_empty_prompt_is_body_rejected() {
    let ws = workspace();
    let config = empty_config();

    let outcome = turn_route(
        &context(),
        Some("Bearer turn-route-token"),
        "sess-1",
        r#"{"prompt":"  "}"#,
        &materials(&ws, &config),
    )
    .await;

    assert_eq!(outcome.status, 400);
    assert_eq!(outcome.rejection, Some(Rejection::BodyRejected));
}

/// 없는 세션: 404 지목 거부.
#[tokio::test]
async fn turn_route_of_missing_session_is_not_found() {
    let ws = workspace();
    let config = empty_config();

    let outcome = turn_route(
        &context(),
        Some("Bearer turn-route-token"),
        "no-such",
        r#"{"prompt":"과제"}"#,
        &materials(&ws, &config),
    )
    .await;

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(Rejection::NotFound));
}

/// 경로에 ../이 낀 세션 ID: 403 접근 범위 거부(범위 밖 이동 시도).
#[tokio::test]
async fn turn_route_with_traversal_id_is_scope_rejected() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let config = empty_config();

    let outcome = turn_route(
        &context(),
        Some("Bearer turn-route-token"),
        "../sess-1",
        r#"{"prompt":"과제"}"#,
        &materials(&ws, &config),
    )
    .await;

    assert_eq!(outcome.status, 403);
    assert_eq!(outcome.rejection, Some(Rejection::ScopeRejected));
}

/// 모델 목록이 빈 설정으로 실행: 실행 재료 준비 실패(500).
#[tokio::test]
async fn turn_route_without_model_is_prepare_failed() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let config = empty_config();

    let outcome = turn_route(
        &context(),
        Some("Bearer turn-route-token"),
        "sess-1",
        r#"{"prompt":"과제"}"#,
        &materials(&ws, &config),
    )
    .await;

    assert_eq!(outcome.status, 500);
    assert_eq!(outcome.rejection, Some(Rejection::TurnPrepareFailed));
}
