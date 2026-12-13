//! 토큰 일치 판정. 받은 토큰과 기대 토큰을 비교해 허용·거부만 정함.

use crate::locale::server::AUTH_REJECTED;

/// 토큰 판정 결과. 일치하면 허용, 그 외는 거부.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenDecision {
    /// 토큰이 기대 값과 일치함.
    Allow,

    /// 토큰이 없거나 일치하지 않음.
    Reject,
}

impl std::fmt::Display for TokenDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Allow => write!(f, "허용"),
            Self::Reject => write!(f, "{AUTH_REJECTED}"),
        }
    }
}

/// 받은 토큰과 기대 토큰을 비교해 판정을 정함. 입력 값은 어디에도 남기지 않음.
pub fn token_decision(received: &str, expected: &str) -> TokenDecision {
    if bytes_match(received.as_bytes(), expected.as_bytes()) {
        TokenDecision::Allow
    } else {
        TokenDecision::Reject
    }
}

/// 바이트 열의 같음을 비교 횟수를 감추지 않고 확인. 길이 다르면 바로 거부.
fn bytes_match(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y)
}
