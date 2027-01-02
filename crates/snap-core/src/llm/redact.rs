//! 서버 오류 요약에서 키·토큰·시크릿·주소성 칸을 가렸음 표시로 바꿈.
//! 가림 대상 판별 규칙은 `hidden`이 담당.

use crate::llm::hidden::is_hidden;
use crate::locale::config::SECRET_REDACTED;

// 키가 붙을 수 있는 칸 구분자.
const TOKEN_SEPARATORS: [char; 12] = [':', '=', '(', ')', '[', ']', '{', '}', ',', '"', '\'', '\\'];

/// 칸을 구분자 조각으로 나눈 뒤 키로 보이는 조각만 가렸음 표시로 바꿈.
pub(super) fn redact_key_parts(token: &str) -> String {
    let mut out = String::new();
    let mut part = String::new();
    for c in token.chars() {
        if !TOKEN_SEPARATORS.contains(&c) {
            part.push(c);
            continue;
        }
        flush_part(&mut out, &mut part);
        out.push(c);
    }
    flush_part(&mut out, &mut part);
    out
}

/// 쌓아 둔 조각이 키로 보이면 가렸음 표시로 바꿔 out에 붙임.
fn flush_part(out: &mut String, part: &mut String) {
    if !part.is_empty() {
        if is_hidden(part) {
            out.push_str(SECRET_REDACTED.as_str());
        } else {
            out.push_str(part);
        }
        part.clear();
    }
}
