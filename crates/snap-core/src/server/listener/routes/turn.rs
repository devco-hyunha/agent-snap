//! 턴 실행 라우트 핸들러. 요청 본문을 정본 `turn_route`에 연결.

use std::sync::Arc;

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::RouterContext;
use crate::server::session::TurnRouteMaterials;
use crate::server::session::turn_route;

/// 턴 실행 핸들러. 본문과 실행 재료를 정본 함수에 넘겨 턴 수행.
pub(super) async fn turn_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = turn_route(
        &ctx,
        header_of(&headers),
        &session_id,
        &body,
        &TurnRouteMaterials {
            project_dir: &state.project,
            config: &state.config,
            config_dir: &state.config_dir,
            live: Arc::clone(&state.live),
            approval: Arc::clone(&state.board),
            interrupts: Arc::clone(&state.interrupts),
            queues: Arc::clone(&state.queues),
        },
    )
    .await;
    json_response(outcome.status, outcome.body)
}
