//! 세션 목록 조회·새 세션 생성 라우트.

use std::path::Path;

use crate::server::session::body::create_body;
use crate::server::session::body_types::ListResponseBody;
use crate::server::session::body_types::SessionSummary;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::routes::allowed;
use crate::server::session::routes::rejected;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;
use crate::session::create_session_file;
use crate::session::list_sessions;
use crate::session::new_session_id;
use crate::session::resolve_session_title;
use crate::session::session_file_in;

/// 세션 목록 조회 라우트.
#[must_use]
pub fn list_sessions_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let ids = list_sessions(project_dir);
    let sessions = ids
        .iter()
        .map(|id| {
            let updated_at = std::fs::metadata(session_file_in(project_dir, id))
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            SessionSummary {
                id: id.clone(),
                name: resolve_session_title(project_dir, id),
                updated_at,
                status: None,
            }
        })
        .collect();
    allowed(RouteBody::Listed(ListResponseBody {
        session_ids: ids,
        sessions,
    }))
}

/// 새 세션 생성 라우트.
#[must_use]
pub fn create_session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let session_id = new_session_id();
    match create_session_file(project_dir, &session_id) {
        Ok(()) => allowed(RouteBody::Created(create_body(&session_id))),
        Err(_) => rejected(Rejection::TurnStoreFailed),
    }
}
