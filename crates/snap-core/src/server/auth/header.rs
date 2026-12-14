//! `Authorization: Bearer` 헤더 값 해석. HTTP 의존 없이 헤더 문자열만 받음.

use crate::consts::request::AUTH_SCHEME;
use crate::server::auth::check::TokenDecision;

/// 헤더 값에서 토큰을 꺼냄. `Bearer` 접두 뒤 공백은 개수 상관없이 건너뜀.
/// 접두가 없거나 토큰이 비어 있으면 `None`.
pub fn bearer_token(header_value: &str) -> Option<&str> {
    let token = header_value.strip_prefix(AUTH_SCHEME)?.trim_start();
    if token.is_empty() { None } else { Some(token) }
}

/// 헤더 값과 기대 토큰으로 판정을 정함. 헤더가 없거나 형식이 맞지 않으면 거부.
pub fn bearer_decision(header_value: Option<&str>, expected: &str) -> TokenDecision {
    match header_value.and_then(bearer_token) {
        Some(token) => crate::server::auth::check::token_decision(token, expected),
        None => TokenDecision::Reject,
    }
}
