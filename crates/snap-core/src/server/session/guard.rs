//! 세션 라우트 요청 가드. 토큰 인증과 접근 범위를 요청 처리 전에 확인함.
//! 세션 동작은 04-1 `session/`이 맡고 여기서는 확인만 함.

use std::path::Path;

use crate::config::secret_string::SecretString;
use crate::server::auth::check::TokenDecision;
use crate::server::auth::header::bearer_decision;
use crate::server::session::rejection::Rejection;
use crate::session::AddressError;
use crate::session::address_session;

/// 토큰 인증 확인. 헤더가 없거나 토큰이 일치하지 않으면 거부.
pub fn check_token(header_value: Option<&str>, expected: &SecretString) -> Result<(), Rejection> {
    match bearer_decision(header_value, expected.expose()) {
        TokenDecision::Allow => Ok(()),
        TokenDecision::Reject => Err(Rejection::AuthRejected),
    }
}

/// 접근 범위 확인. 지정한 프로젝트 폴더 아래 세션 ID만 허용(결정 69).
/// 04-1 지목 함수의 거부 상태를 그대로 가드 결과로 옮김.
pub fn check_scope(project_dir: &Path, session_id: &str) -> Result<(), Rejection> {
    match address_session(project_dir, session_id) {
        Ok(_) => Ok(()),
        Err(AddressError::OutOfScope) => Err(Rejection::ScopeRejected),
        Err(AddressError::NotFound) => Err(Rejection::NotFound),
    }
}
