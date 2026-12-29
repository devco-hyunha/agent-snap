//! 세션 라우트 진입. 지목·이어 가기와 하위 관리·변경·턴·설정 라우트 재수출.

use std::path::Path;

use crate::server::session::body::address_body;
use crate::server::session::body::continue_body;
use crate::server::session::body::parse_continue_body;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;
use crate::session::resume_session;

pub use crate::server::session::routes_manage::create_session_route;
pub use crate::server::session::routes_manage::list_sessions_route;
pub use crate::server::session::routes_mutate::archive_session_route;
pub use crate::server::session::routes_mutate::rename_session_route;
pub use crate::server::session::routes_settings::read_settings_route;
pub use crate::server::session::routes_settings::write_settings_route;
pub use crate::server::session::routes_turn::turn_route;

/// 지목 라우트.
#[must_use]
pub fn session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
) -> RouteOutcome {
    let guarded = check_token(header_value, &context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    match guarded {
        Ok(()) => allowed(RouteBody::Addressed(address_body(session_id))),
        Err(rejection) => rejected(rejection),
    }
}

/// 이어 가기 라우트.
#[must_use]
pub fn continue_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
    body_text: &str,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    if parse_continue_body(body_text).is_err() {
        return rejected(Rejection::BodyRejected);
    }
    if let Err(rejection) = check_scope(project_dir, session_id) {
        return rejected(rejection);
    }
    match resume_session(project_dir, session_id) {
        Ok(resumed) => allowed(RouteBody::Continued(continue_body(session_id, &resumed))),
        Err(_) => rejected(Rejection::ReadFailed),
    }
}

pub(super) fn allowed(body: RouteBody) -> RouteOutcome {
    RouteOutcome {
        status: 200,
        rejection: None,
        body: Some(body),
    }
}

pub(super) fn rejected(rejection: Rejection) -> RouteOutcome {
    RouteOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
        body: None,
    }
}
