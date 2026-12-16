//! 언어 혼합 제외 표식 처리. 코드 블록·인라인 코드를 뺀 본문 구간을 찾는다.

use crate::consts::monitor::LANGUAGE_MIX_BACKSLASH;
use crate::consts::monitor::LANGUAGE_MIX_CODE_FENCE;
use crate::consts::monitor::LANGUAGE_MIX_SLASH;

/// 제외 표식을 뺀 본문 구간 목록. (시작, 끝)은 원문 문자 위치.
#[must_use]
pub fn prose_span(text: &str) -> Vec<(usize, usize)> {
    let masked = mask_paths(&mask_code(text));
    let mut spans = Vec::new();
    let mut start: Option<usize> = None;
    let mut char_pos = 0;
    for ch in masked.chars() {
        if !ch.is_whitespace() {
            start.get_or_insert(char_pos);
        } else if let Some(begin) = start.take() {
            spans.push((begin, char_pos));
        }
        char_pos += 1;
    }
    if let Some(begin) = start {
        spans.push((begin, char_pos));
    }
    spans
}

/// 코드 자리를 빈칸으로 바꾼 문자열. 표식이 짝이 없으면 끝까지 코드 취급.
/// 인라인 코드와 코드 블록은 같은 표식이라 켜짐 상태 하나로 함께 제외한다.
fn mask_code(text: &str) -> String {
    let mut masked = String::with_capacity(text.len());
    let mut in_code = false;
    for ch in text.chars() {
        if ch == LANGUAGE_MIX_CODE_FENCE {
            in_code = !in_code;
            masked.push(' ');
            continue;
        }
        if in_code {
            masked.push(' ');
            continue;
        }
        masked.push(ch);
    }
    masked
}

/// 경로 구간을 빈칸으로 바꾼 문자열. 경로 표식이 있으면서 경로 자리일 때만 제외.
fn mask_paths(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut masked = String::with_capacity(text.len());
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if is_path_mark(ch) && has_path_context(&chars, index) {
            let mut end = index + 1;
            while end < chars.len() && is_path_body(chars[end]) {
                end += 1;
            }
            masked.extend(std::iter::repeat_n(' ', end - index));
            index = end;
            continue;
        }
        masked.push(ch);
        index += 1;
    }
    masked
}

/// 경로 표식인지 확인. 슬래시와 역슬래시.
fn is_path_mark(ch: char) -> bool {
    ch == LANGUAGE_MIX_SLASH || ch == LANGUAGE_MIX_BACKSLASH
}

/// 경로 표식 주변이 경로 자리인지 확인. 앞이 경로 자리 문자이고 뒤가 경로 본문이면 경로 자리.
fn has_path_context(chars: &[char], index: usize) -> bool {
    // 앞 글자가 한글이면 슬래시 뒤 한자·가나는 경로가 아니라 본문으로 본다.
    let before_is_text = index
        .checked_sub(1)
        .is_some_and(|i| chars[i].is_alphanumeric() && !is_hangul(chars[i]));
    let after_is_body = chars.get(index + 1).is_some_and(|&ch| is_path_body(ch));
    before_is_text && after_is_body
}

/// 한글 글자인지 확인. 패치움·자모·양성 가견을 함께 본다.
fn is_hangul(ch: char) -> bool {
    matches!(ch,
        '\u{1100}'..='\u{11FF}'
        | '\u{3130}'..='\u{318F}'
        | '\u{AC00}'..='\u{D7A3}'
    )
}

/// 경로 본문에 속할 문자인지 확인. 영숫자와 경로에 흔한 기호만 본문으로 본다.
fn is_path_body(ch: char) -> bool {
    ch.is_alphanumeric()
        || matches!(
            ch,
            '.' | '_' | '-' | LANGUAGE_MIX_SLASH | LANGUAGE_MIX_BACKSLASH
        )
}
