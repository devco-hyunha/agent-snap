//! 세션 이름 변경·아카이브 변경 라우트.

use std::path::Path;

use crate::server::session::body::parse_rename_body;
use crate::server::session::body_types::RenameResponseBody;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::routes::allowed;
use crate::server::session::routes::rejected;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;
use crate::session::archive_session;
use crate::session::read_session_name;
use crate::session::write_session_name;

/// 세션 이름 변경 라우트.
#[must_use]
pub fn rename_session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
    body_text: &str,
) -> RouteOutcome {
    let guarded = check_token(header_value, &context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(rejection);
    }
    let Ok(body) = parse_rename_body(body_text) else {
        return rejected(Rejection::BodyRejected);
    };
    if write_session_name(project_dir, session_id, &body.name).is_err() {
        return rejected(Rejection::TurnStoreFailed);
    }
    allowed(RouteBody::Renamed(RenameResponseBody { name: body.name }))
}

/// 세션 아카이브 라우트.
#[must_use]
pub fn archive_session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
) -> RouteOutcome {
    let guarded = check_token(header_value, &context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(rejection);
    }
    let name = read_session_name(project_dir, session_id).unwrap_or_else(|| session_id.to_owned());
    if archive_session(project_dir, session_id).is_err() {
        return rejected(Rejection::TurnStoreFailed);
    }
    allowed(RouteBody::Archived(RenameResponseBody { name }))
}
