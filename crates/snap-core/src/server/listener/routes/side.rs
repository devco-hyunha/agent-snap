//! 사이드 채팅 라우트 핸들러. 메인 세션과 격리된 별도 스레드 조회와 전송.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::RouterContext;
use crate::server::side::routes::side_get_route;
use crate::server::side::routes::side_post_route;
use crate::server::side::run::SideRunMaterials;

/// 사이드 채팅 조회 핸들러. 별도 스레드 메시지 목록 반환.
pub(super) async fn side_get_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = side_get_route(&ctx, header_of(&headers), &session_id, &state.project);
    json_response(outcome.status, outcome.body)
}

/// 사이드 채팅 전송 핸들러. 메시지 저장과 단발 모델 실행 결과 반환.
pub(super) async fn side_post_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let materials = SideRunMaterials {
        project_dir: &state.project,
        config: &state.config,
        config_dir: &state.config_dir,
    };
    let outcome = side_post_route(&ctx, header_of(&headers), &session_id, &materials, &body).await;
    json_response(outcome.status, outcome.body)
}
