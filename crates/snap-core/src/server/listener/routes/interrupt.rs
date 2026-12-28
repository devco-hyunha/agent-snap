//! interrupt 라우트 핸들러. 멈춤 표시 설정과 멈춘 지점 저장 연결.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::reply::status_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::state::AppState;
use crate::server::session::interrupt_route;
use crate::server::session::interrupt_types::InterruptContext;

/// interrupt 핸들러. 표시를 세우고 멈춘 지점 저장.
pub(super) async fn interrupt_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let ctx = InterruptContext {
        token: state.token.token(),
        interrupts: &state.interrupts,
        live: &state.live,
    };
    let outcome = interrupt_route(&ctx, header_of(&headers), &session_id, &state.project);
    let body = serde_json::json!({
        "session_id": session_id,
        "interrupted": outcome.rejection.is_none(),
    });
    status_response(outcome.status, body)
}
