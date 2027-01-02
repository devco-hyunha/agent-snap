//! 세션 조회·목록·생성·이어가기·이름 변경·아카이브 라우트 핸들러.

use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::session_scope::ProjectQuery;
use crate::server::listener::routes::session_scope::authorize_project_scope;
use crate::server::listener::routes::session_status::fill_continue_window;
use crate::server::listener::routes::session_status::fill_session_statuses;
use crate::server::listener::routes::state::AppState;
use crate::server::session::RouterContext;
use crate::server::session::archive_session_route;
use crate::server::session::continue_route;
use crate::server::session::create_session_route;
use crate::server::session::list_sessions_route;
use crate::server::session::rename_session_route;
use crate::server::session::session_route;

fn ctx_of(state: &AppState) -> RouterContext {
    RouterContext {
        token: state.token.token().clone(),
    }
}

/// 지목 라우트 핸들러(`GET /session/{id}?project=<경로>`).
pub(super) async fn session_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Query(query): Query<ProjectQuery>,
) -> Response {
    let project = match authorize_project_scope(&state, &headers, &query) {
        Ok(dir) => dir,
        Err(resp) => return *resp,
    };
    let outcome = session_route(&ctx_of(&state), header_of(&headers), &session_id, &project);
    json_response(outcome.status, outcome.body)
}

/// 이어 가기 라우트 핸들러.
pub(super) async fn continue_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let project = state.workspace.project_for_session(&session_id);
    let mut outcome = continue_route(
        &ctx_of(&state),
        header_of(&headers),
        &session_id,
        &project,
        &body,
    );
    fill_continue_window(&state, &mut outcome.body);
    json_response(outcome.status, outcome.body)
}

/// 세션 목록 조회 핸들러(`GET /sessions?project=<경로>`).
pub(super) async fn list_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ProjectQuery>,
) -> Response {
    let project = match authorize_project_scope(&state, &headers, &query) {
        Ok(dir) => dir,
        Err(resp) => return *resp,
    };
    let mut outcome = list_sessions_route(&ctx_of(&state), header_of(&headers), &project);
    fill_session_statuses(&state, &mut outcome.body);
    json_response(outcome.status, outcome.body)
}

/// 새 세션 생성 핸들러. 생성 성공 시 세션에 현재 작업 폴더를 고정하고 `SessionStart` 훅을 실행.
pub(super) async fn create_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let project = state.workspace.current();
    let outcome = create_session_route(&ctx_of(&state), header_of(&headers), &project);
    if outcome.status == 200
        && let Some(crate::server::session::RouteBody::Created(ref created)) = outcome.body
    {
        state.workspace.bind_session(&created.session_id, project);
        fire_session_hook(
            &state,
            crate::consts::hooks::HOOK_EVENT_SESSION_START,
            &created.session_id,
        )
        .await;
    }
    json_response(outcome.status, outcome.body)
}

/// 세션 이름 변경 핸들러.
pub(super) async fn rename_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let project = state.workspace.project_for_session(&session_id);
    let outcome = rename_session_route(
        &ctx_of(&state),
        header_of(&headers),
        &session_id,
        &project,
        &body,
    );
    json_response(outcome.status, outcome.body)
}

/// 세션 아카이브 핸들러.
pub(super) async fn archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let project = state.workspace.project_for_session(&session_id);
    let outcome =
        archive_session_route(&ctx_of(&state), header_of(&headers), &session_id, &project);
    if outcome.status == 200 {
        state.prompts.remove(&session_id);
        crate::tools::symbol::lsp::client::shutdown_lsp_session(&session_id);
        fire_session_hook(
            &state,
            crate::consts::hooks::HOOK_EVENT_SESSION_END,
            &session_id,
        )
        .await;
    }
    json_response(outcome.status, outcome.body)
}

/// 세션 생애주기 이벤트(`SessionStart`·`SessionEnd`) 훅 실행 헬퍼.
async fn fire_session_hook(state: &AppState, event: &str, session_id: &str) {
    let effective = state.runtime_settings.effective_config(&state.config);
    let bg = crate::tools::BackgroundList::new();
    let project = state.workspace.project_for_session(session_id);
    let ctx = crate::tools::ToolContext::new(
        &project,
        &state.config_dir,
        &effective,
        &crate::run::RejectAll,
        tokio_util::sync::CancellationToken::new(),
        &bg,
    );
    let _ = crate::agent::tool::hooks::run_lifecycle_hooks(
        event,
        &serde_json::json!({ "session_id": session_id }),
        &ctx,
    )
    .await;
}
