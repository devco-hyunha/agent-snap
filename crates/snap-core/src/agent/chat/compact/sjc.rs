//! 경량 출처 검증(SJC). 요약 속 경로·오류 코드 후보의 원본 대화 존재 대조.

use crate::agent::chat::compact::types::SjcVerdict;
use crate::agent::types::RecordedMessage;

/// 요약 본문에 등장하는 파일 경로·오류 코드 후보가 원본 대화에 존재하는지 검증.
#[must_use]
pub fn verify_summary_sources(summary: &str, source: &[RecordedMessage]) -> SjcVerdict {
    let corpus: String = source
        .iter()
        .map(|m| m.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let mut ungrounded = Vec::new();
    for token in extract_claim_tokens(summary) {
        if !corpus.contains(&token) && !ungrounded.contains(&token) {
            ungrounded.push(token);
        }
    }
    SjcVerdict {
        grounded: ungrounded.is_empty(),
        ungrounded,
    }
}

/// 요약 문자열에서 파일 경로(`/`, `.rs` 등) 및 오류 코드(`E0382` 등) 후보 추출.
fn extract_claim_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|c: char| {
            matches!(
                c,
                '`' | '\'' | '"' | ',' | ';' | '(' | ')' | '[' | ']' | ':' | '.'
            )
        });
        if token.len() < 4 {
            continue;
        }
        if looks_like_path(token) || looks_like_error_code(token) {
            out.push(token.to_owned());
        }
    }
    out
}

/// 확장자가 붙은 상대 경로 형태 판별.
fn looks_like_path(token: &str) -> bool {
    token.contains('/')
        && token.contains('.')
        && !token.starts_with("http://")
        && !token.starts_with("https://")
}

/// Rust/컴파일러 오류 코드(`E0xxx` 등) 형태 판별.
fn looks_like_error_code(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() == 5 && bytes[0] == b'E' && bytes[1..].iter().all(u8::is_ascii_digit)
}
