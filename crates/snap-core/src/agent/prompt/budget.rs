//! 시스템 프롬프트 UTF-8 경계 안전 바이트 예산 절단.

use crate::locale::agent::SYSTEM_PROMPT_TRUNCATED_MARK;

/// 바이트 상한을 넘기면 UTF-8 문자 경계에 맞춰 자르고 생략 표시를 붙임.
#[must_use]
pub fn truncate_utf8_bytes(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let marker = format!("\n{SYSTEM_PROMPT_TRUNCATED_MARK}");
    if max_bytes <= marker.len() {
        return slice_utf8(text, max_bytes).to_owned();
    }
    let keep = max_bytes - marker.len();
    let head = slice_utf8(text, keep).trim_end();
    format!("{head}{marker}")
}

/// UTF-8 문자 경계를 넘지 않는 앞부분 슬라이스 반환.
fn slice_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
