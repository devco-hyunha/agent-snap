//! 설정 조회와 쓰기 라우트 핸들러.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::RouterContext;
use crate::server::session::read_settings_route;
use crate::server::session::write_settings_route;

/// 설정 조회 핸들러. 현재 적용된 큐 깊이 반환.
pub(super) async fn read_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = read_settings_route(
        &ctx,
        header_of(&headers),
        &state.project,
        state.config.agent.queue_depth,
    );
    json_response(outcome.status, outcome.body)
}

/// 설정 쓰기 핸들러. 큐 깊이를 받아 설정 파일에 기록.
pub(super) async fn write_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = write_settings_route(&ctx, header_of(&headers), &body, &state.project);
    json_response(outcome.status, outcome.body)
}
