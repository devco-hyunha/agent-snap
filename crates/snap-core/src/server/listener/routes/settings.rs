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

/// 설정 조회 핸들러. 사용자 설정 폴더와 런타임 보드 기준 큐 깊이 반환.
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
        &state.config_dir,
        state.runtime_settings.queue_depth(),
    );
    json_response(outcome.status, outcome.body)
}

/// 설정 쓰기 핸들러. 사용자 설정 폴더에 기록하고 런타임 보드에 즉시 반영.
pub(super) async fn write_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = write_settings_route(&ctx, header_of(&headers), &body, &state.config_dir);
    if outcome.status == 200
        && let Some(crate::server::session::RouteBody::Settings(ref saved)) = outcome.body
    {
        state.runtime_settings.apply_saved(saved);
    }
    json_response(outcome.status, outcome.body)
}
