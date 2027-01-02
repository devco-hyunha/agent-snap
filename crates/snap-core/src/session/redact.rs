//! 기록 지점 가리기. 저장·로그 기록 전에 도구 출력·대화 텍스트를 가림.
//! 1차: 알고 있는 키·base_url 재가리기. 2차: 어림 가리기.

use crate::config::secret_string::SecretString;
use crate::locale::config::SECRET_REDACTED;
use crate::tools::has_secret_fragment;

/// 기록에 넣기 전에 거치는 가리기. 알고 있는 비밀 문자열 목록을 함께 들고 다님.
#[derive(Debug, Clone, Default)]
pub struct RecordRedactor {
    /// 알고 있는 키·엔드포인트 주소. 재가리기에 씀.
    secrets: Vec<SecretString>,
}

impl RecordRedactor {
    /// 비밀 없는 가리기.
    pub fn new() -> Self {
        Self::default()
    }

    /// 알고 있는 키·base_url을 함께 가리기에 더함. 빈 문자열은 넣지 않음.
    pub fn add_secret(&mut self, secret: SecretString) {
        if !secret.expose().is_empty() {
            self.secrets.push(secret);
        }
    }

    /// 저장·로그에 남길 텍스트로 가림. 재가리기 후 어림 가리 거침.
    pub fn redact(&self, text: &str) -> String {
        let known = self.redact_known(text);
        redact_text(&known)
    }

    /// 1차: 알고 있는 키·주소를 가렸음 표시로 바꿈.
    fn redact_known(&self, text: &str) -> String {
        self.secrets.iter().fold(text.to_owned(), |text, secret| {
            text.replace(secret.expose(), SECRET_REDACTED.as_str())
        })
    }
}

/// 2차: 어림 가리기. 글자·접두 표식 기준에 걸리는 덩어리를 가렸음 표시로 바꿈.
/// 로그 기록도 이 창구를 거침.
pub fn redact_text(text: &str) -> String {
    if !has_secret_fragment(text) {
        return text.to_owned();
    }
    let mut masked = redact_flagged_lines(text);
    // 덩어리 자르기로 잡히지 않는 비밀이 남으면(표식 표현 등) 통째로 가림.
    if has_secret_fragment(&masked) {
        masked = SECRET_REDACTED.to_owned();
    }
    masked
}

/// 줄마다 비밀 조각 규칙에 걸린 덩어리만 가림.
fn redact_flagged_lines(text: &str) -> String {
    text.lines()
        .map(redact_line_by_chunk)
        .collect::<Vec<String>>()
        .join("\n")
}

/// 한 줄을 구분 문자 덩어리로 나눠 걸리는 덩어리만 가림.
fn redact_line_by_chunk(line: &str) -> String {
    let mut out = String::new();
    let mut chunk = String::new();
    for c in line.chars() {
        if !is_chunk_separator(c) {
            chunk.push(c);
            continue;
        }
        flush_chunk(&mut out, &mut chunk);
        out.push(c);
    }
    flush_chunk(&mut out, &mut chunk);
    out
}

/// 쌓아 둔 덩어리가 비밀 조각이면 가렸음 표시로 바꿔 out에 붙임.
fn flush_chunk(out: &mut String, chunk: &mut String) {
    if chunk.is_empty() {
        return;
    }
    if has_secret_fragment(chunk) {
        out.push_str(SECRET_REDACTED.as_str());
    } else {
        out.push_str(chunk);
    }
    chunk.clear();
}

/// 덩어리를 자르는 구분 문자. `secret_check`의 구분 문자에 붙여쓰기 기호를 더함.
fn is_chunk_separator(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '.' | ',' | '/' | ';' | ':' | '}' | '"' | '=' | '(' | ')' | '[' | ']'
    )
}
