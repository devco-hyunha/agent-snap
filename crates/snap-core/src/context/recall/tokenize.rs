//! 코드 식별자(`camelCase`/`snake_case`/경로) 및 한국어 2-gram 토크나이저.

/// 문자열을 검색용 소문자 토큰 목록으로 분할.
#[must_use]
pub fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut ascii_buf = String::new();
    let mut hangul_buf = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            flush_hangul(&mut hangul_buf, &mut tokens);
            ascii_buf.push(ch);
        } else if is_hangul(ch) {
            flush_ascii(&mut ascii_buf, &mut tokens);
            hangul_buf.push(ch);
        } else {
            flush_ascii(&mut ascii_buf, &mut tokens);
            flush_hangul(&mut hangul_buf, &mut tokens);
        }
    }
    flush_ascii(&mut ascii_buf, &mut tokens);
    flush_hangul(&mut hangul_buf, &mut tokens);
    tokens
}

/// 완성형 한글 여부 판별.
fn is_hangul(ch: char) -> bool {
    ('\u{AC00}'..='\u{D7A3}').contains(&ch)
}

/// ASCII 식별자를 원문 소문자 + `camelCase` 조각으로 분할.
fn flush_ascii(buf: &mut String, out: &mut Vec<String>) {
    if buf.is_empty() {
        return;
    }
    let full = buf.to_ascii_lowercase();
    out.push(full.clone());
    let parts = split_camel(buf);
    if parts.len() > 1 {
        for part in parts {
            let lower = part.to_ascii_lowercase();
            if lower != full && !lower.is_empty() {
                out.push(lower);
            }
        }
    }
    buf.clear();
}

/// 대소문자 경계 기준 `camelCase` 분할.
fn split_camel(word: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for ch in word.chars() {
        if ch.is_ascii_uppercase() && prev_lower && !cur.is_empty() {
            parts.push(std::mem::take(&mut cur));
        }
        prev_lower = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        cur.push(ch);
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
}

/// 한글 연속 구간을 원문 어절과 2-gram으로 분할.
fn flush_hangul(buf: &mut String, out: &mut Vec<String>) {
    if buf.is_empty() {
        return;
    }
    let chars: Vec<char> = buf.chars().collect();
    out.push(buf.clone());
    if chars.len() >= 2 {
        for pair in chars.windows(2) {
            let bigram: String = pair.iter().collect();
            if bigram != *buf {
                out.push(bigram);
            }
        }
    }
    buf.clear();
}
