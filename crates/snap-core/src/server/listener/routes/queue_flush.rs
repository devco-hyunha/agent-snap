//! 큐 즉시 전달 HTTP 핸들러(`POST /sessions/{id}/queue/flush`).

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::consts::server::TURN_ACCEPTED_STATUS;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::queue_flush_run::spawn_flushed_turn;
use crate::server::listener::routes::queue_flush_types::QueueFlushRequest;
use crate::server::listener::routes::queue_flush_types::QueueFlushResponse;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;
use crate::server::session::turn_body_types::TurnRequestBody;

/// 대기 중인 큐 항목을 즉시 꺼내 새 턴으로 실행.
pub(super) async fn queue_flush_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    if let Err(rejection) = check_scope(&state.project, &session_id) {
        return json_response::<()>(status_of(rejection), None);
    }
    let Ok(req) = parse_flush_request(&body) else {
        return json_response::<()>(400, None);
    };
    let queued = state.queues.drain(&session_id);
    if queued.is_empty() {
        return json_response(200, Some(QueueFlushResponse::empty(session_id)));
    }
    let count = queued.len();
    let parsed = TurnRequestBody {
        prompt: queued.join("\n"),
        model: req.model,
        plan_mode: req.plan_mode,
        attachments: Vec::new(),
        client_id: req.client_id,
        context_files: Vec::new(),
        context_items: Vec::new(),
    };
    spawn_flushed_turn(state, session_id.clone(), parsed);
    json_response(
        TURN_ACCEPTED_STATUS,
        Some(QueueFlushResponse {
            session_id,
            flushed: true,
            count,
        }),
    )
}

fn parse_flush_request(body: &str) -> Result<QueueFlushRequest, serde_json::Error> {
    if body.trim().is_empty() {
        Ok(QueueFlushRequest::default())
    } else {
        serde_json::from_str(body)
    }
}
