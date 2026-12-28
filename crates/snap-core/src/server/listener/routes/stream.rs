//! SSE 스트림 라우트 핸들러. 저장 턴 재생과 실시간 이벤트 복구.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::consts::server::LAST_EVENT_ID_HEADER;
use crate::server::listener::reply::sse_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::state::AppState;
use crate::server::stream::StreamContext;
use crate::server::stream::live_stream_route;
use crate::server::stream::stream_route;
use crate::server::stream::types::LiveContext;

/// 표시 스트림 핸들러. 결과를 SSE 서식 이벤트로 반환.
pub(super) async fn stream_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = stream_route(
        &StreamContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &session_id,
        &state.project,
    );
    sse_response(outcome.status, &outcome.events)
}

/// 실시간 세션 스트림 핸들러. `Last-Event-ID` 이후 이벤트만 전송.
pub(super) async fn live_stream_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let last_event_id = headers
        .get(LAST_EVENT_ID_HEADER)
        .and_then(|value| value.to_str().ok());
    let outcome = live_stream_route(
        &LiveContext {
            token: state.token.token(),
            board: &state.live,
        },
        header_of(&headers),
        last_event_id,
        &session_id,
        &state.project,
    );
    sse_response(outcome.status, &outcome.events)
}
