//! 세션 라우트 진입. 요청 신호를 받아 가드를 거친 뒤 04-1 함수를 부르고
//! 응답 신호로 돌려줌. HTTP 배선·리스너는 범위가 아니고 신호 변환만 맡음.
//! 확인 순서: 토큰 인증 → 본문 해석 → 접근 범위(결정 69) → 04-1 호출.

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

/// 지목 라우트. 토큰 인증 뒤 세션 ID 존재 확인까지만 함.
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

/// 이어 가기 라우트. 토큰 인증 뒤 본문을 해석하고 지목을 거친 뒤 04-1 이어 가기를 부름.
#[must_use]
pub fn continue_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    body_text: &str,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let body = match parse_continue_body(body_text) {
        Ok(body) => body,
        Err(_) => return rejected(Rejection::BodyRejected),
    };
    let project_dir = std::path::PathBuf::from(&body.project);
    if let Err(rejection) = check_scope(&project_dir, session_id) {
        return rejected(rejection);
    }
    match resume_session(&project_dir, session_id) {
        Ok(resumed) => allowed(RouteBody::Continued(continue_body(session_id, &resumed))),
        Err(_) => rejected(Rejection::ReadFailed),
    }
}

/// 통과 결과.
fn allowed(body: RouteBody) -> RouteOutcome {
    RouteOutcome {
        status: 200,
        rejection: None,
        body: Some(body),
    }
}

/// 거부 결과. 거부 구분별 상태 코드를 붙임.
fn rejected(rejection: Rejection) -> RouteOutcome {
    RouteOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
        body: None,
    }
}
