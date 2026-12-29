//! 아카이브 세션 조회·복원 및 세션 분기(복제) 라우트 핸들러.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::session_extra_types::ArchivedSessionsResponse;
use crate::server::listener::routes::session_extra_types::ForkSessionRequest;
use crate::server::listener::routes::session_extra_types::ForkSessionResponse;
use crate::server::listener::routes::session_extra_types::RestoreSessionResponse;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;
use crate::session::fork_session;
use crate::session::list_archived_sessions;
use crate::session::restore_archived_session;

/// 아카이브 세션 목록 조회 핸들러.
pub(super) async fn archived_list_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let sessions = list_archived_sessions(&state.project);
    json_response(200, Some(ArchivedSessionsResponse { sessions }))
}

/// 아카이브 세션 복원 핸들러.
pub(super) async fn restore_archived_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    match restore_archived_session(&state.project, &session_id) {
        Ok(true) => json_response(
            200,
            Some(RestoreSessionResponse {
                session_id,
                restored: true,
            }),
        ),
        Ok(false) => json_response::<()>(404, None),
        Err(_) => json_response::<()>(500, None),
    }
}

/// 세션 분기(복제) 핸들러.
pub(super) async fn fork_session_handler(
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
    let req: ForkSessionRequest = if body.trim().is_empty() {
        ForkSessionRequest::default()
    } else {
        match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(_) => return json_response::<()>(400, None),
        }
    };
    match fork_session(&state.project, &session_id, req.max_turns) {
        Ok(Some(new_id)) => json_response(201, Some(ForkSessionResponse { session_id: new_id })),
        Ok(None) => json_response::<()>(404, None),
        Err(_) => json_response::<()>(500, None),
    }
}
