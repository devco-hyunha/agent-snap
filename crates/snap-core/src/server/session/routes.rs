//! 세션 라우트 진입. 지목·이어 가기·생성·턴 실행 요청을 가드 뒤 코어 세션 함수로 이어 준다.
//! 확인 순서: 토큰 인증 → 본문 해석 → 접근 범위 → 코어 호출. HTTP 배선·리스너는 신호 변환만 맡음.

use std::path::Path;

use crate::server::session::body::address_body;
use crate::server::session::body::continue_body;
use crate::server::session::body::create_body;
use crate::server::session::body::parse_continue_body;
use crate::server::session::body::turn_body;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::server::session::turn_body::parse_turn_body;
use crate::server::session::turn_run::TurnRunError;
use crate::server::session::turn_run::TurnRunMaterials;
use crate::server::session::turn_run::run_and_store_turn;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;
use crate::server::session::types::TurnRouteMaterials;
use crate::session::create_session_file;
use crate::session::new_session_id;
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

/// 이어 가기 라우트. 토큰 인증 뒤 본문을 해석하고 지목을 거친 뒤 코어 이어 가기를 부름.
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

/// 새 세션 생성 라우트. 토큰 인증 뒤 세션 파일을 만들고 새 세션 ID를 돌려줌.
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

/// 턴 실행 라우트. 토큰 인증 뒤 본문을 해석하고 지목을 거친 뒤 `AgentLoop`를 실제로 돌림.
/// 실행 재료(설정·설정 폴더)는 호출부가 문맥에 담아 넘김.
pub async fn turn_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    body_text: &str,
    materials: &TurnRouteMaterials<'_>,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let body = match parse_turn_body(body_text) {
        Ok(body) => body,
        Err(_) => return rejected(Rejection::BodyRejected),
    };
    if let Err(rejection) = check_scope(materials.project_dir, session_id) {
        return rejected(rejection);
    }
    let run_materials = TurnRunMaterials::from_route(materials);
    match run_and_store_turn(&run_materials, session_id, &body).await {
        Ok(turn) => allowed(RouteBody::Turned(turn_body(session_id, &turn))),
        Err(TurnRunError::PrepareFailed) => rejected(Rejection::TurnPrepareFailed),
        Err(TurnRunError::StoreFailed) => rejected(Rejection::TurnStoreFailed),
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
