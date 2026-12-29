//! 세션 조회·목록·생성·이어가기·이름 변경·아카이브 라우트 핸들러.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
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

/// 지목 라우트 핸들러.
pub(super) async fn session_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = session_route(
        &ctx_of(&state),
        header_of(&headers),
        &session_id,
        &state.project,
    );
    json_response(outcome.status, outcome.body)
}

/// 이어 가기 라우트 핸들러.
pub(super) async fn continue_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let mut outcome = continue_route(
        &ctx_of(&state),
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    fill_continue_window(&state, &mut outcome.body);
    json_response(outcome.status, outcome.body)
}

/// 세션 목록 조회 핸들러.
pub(super) async fn list_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let mut outcome = list_sessions_route(&ctx_of(&state), header_of(&headers), &state.project);
    fill_session_statuses(&state, &mut outcome.body);
    json_response(outcome.status, outcome.body)
}

/// 새 세션 생성 핸들러.
pub(super) async fn create_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let outcome = create_session_route(&ctx_of(&state), header_of(&headers), &state.project);
    json_response(outcome.status, outcome.body)
}

/// 세션 이름 변경 핸들러.
pub(super) async fn rename_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let outcome = rename_session_route(
        &ctx_of(&state),
        header_of(&headers),
        &session_id,
        &state.project,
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
    let outcome = archive_session_route(
        &ctx_of(&state),
        header_of(&headers),
        &session_id,
        &state.project,
    );
    json_response(outcome.status, outcome.body)
}
