//! 입력(전송) 토큰 추정. 서버가 사용량을 주지 않을 때 글자 수로 어림.
//! 4글자당 1토큰 어림은 서버마다 토크나이저가 달라 틀릴 수 있음.

use crate::consts::session::CHARS_PER_TOKEN_DIVISOR;

/// 글자 목록 전체의 입력 토큰 추정. 4글자당 1토큰 어림, 최소 1.
pub fn estimate_prompt_tokens(texts: &[&str]) -> u64 {
    let total_chars: usize = texts.iter().map(|text| text.chars().count()).sum();
    let tokens = total_chars.div_ceil(CHARS_PER_TOKEN_DIVISOR);
    tokens.max(1) as u64
}
