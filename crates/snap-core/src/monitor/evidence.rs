//! 원문 조각 발췌. 문장/줄 단위 원문에서 선택 구간을 순수 함수로 자름.

use crate::consts::monitor::EVIDENCE_SNIPPET_MAX_CHARS;

/// 원문에서 선택 구간을 그대로 잘라 조각으로 되돌림. 구간이 발췌 상한을 넘으면 상한까지.
#[must_use]
pub fn excerpt(text: &str, start: usize, end: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let from = start.min(chars.len());
    let to = end
        .clamp(from, chars.len())
        .min(from + EVIDENCE_SNIPPET_MAX_CHARS);
    chars[from..to].iter().collect()
}

/// 지점 문자가 속한 줄 원문(줄개행·앞 공백 제외)을 그대로 싣음. 상한을 넘으면 상한까지.
#[must_use]
pub fn line_at(text: &str, position: usize) -> String {
    let mut char_pos = 0usize;
    for line in text.split_inclusive('\n') {
        let line_len = line.chars().count();
        if position < char_pos + line_len {
            let body = line.trim_end_matches(['\n', '\r']);
            return excerpt(body, 0, body.chars().count());
        }
        char_pos += line_len;
    }
    String::new()
}
