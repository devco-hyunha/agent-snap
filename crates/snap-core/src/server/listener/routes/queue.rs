//! 중간 지시 큐(추가·수정·취소) 라우트 핸들러.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::reply::status_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::state::AppState;
use crate::server::session::queue_delete_route;
use crate::server::session::queue_route;
use crate::server::session::queue_types::QueueContext;
use crate::server::session::queue_update_route;

/// 중간 지시 추가 핸들러. 지시를 세션 큐에 적재.
pub(super) async fn queue_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let ctx = queue_ctx(&state);
    let outcome = queue_route(
        &ctx,
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    let body = serde_json::json!({
        "session_id": session_id,
        "queued": outcome.rejection.is_none(),
        "reason": outcome.reason,
    });
    status_response(outcome.status, body)
}

/// 큐 지시 수정 핸들러. 인덱스 지시를 새 메시지로 교체.
pub(super) async fn queue_update_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((session_id, index)): Path<(String, usize)>,
    body: String,
) -> Response {
    let ctx = queue_ctx(&state);
    let outcome = queue_update_route(
        &ctx,
        header_of(&headers),
        &session_id,
        index,
        &state.project,
        &body,
    );
    let body = serde_json::json!({
        "session_id": session_id,
        "updated": outcome.rejection.is_none(),
    });
    status_response(outcome.status, body)
}

/// 큐 지시 취소 핸들러. 인덱스 지시를 큐에서 제거.
pub(super) async fn queue_delete_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((session_id, index)): Path<(String, usize)>,
) -> Response {
    let ctx = queue_ctx(&state);
    let outcome = queue_delete_route(
        &ctx,
        header_of(&headers),
        &session_id,
        index,
        &state.project,
    );
    let body = serde_json::json!({
        "session_id": session_id,
        "removed": outcome.rejection.is_none(),
    });
    status_response(outcome.status, body)
}

/// 공유 상태에서 큐 라우트 컨텍스트 조립.
fn queue_ctx(state: &AppState) -> QueueContext<'_> {
    QueueContext {
        token: state.token.token(),
        queues: &state.queues,
        live: &state.live,
        depth: state.runtime_settings.queue_depth(),
    }
}
