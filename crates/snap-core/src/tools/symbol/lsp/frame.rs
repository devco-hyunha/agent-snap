//! `Content-Length` 프레임 인코딩·디코딩. 헤더와 본문 분리만 맡음.

use serde_json::Value;

/// 헤더 줄 접두. 길이 값만 뽑아 씀.
const CONTENT_LENGTH_PREFIX: &str = "Content-Length: ";

/// 헤더 블록과 본문을 나누는 빈 줄.
const HEADER_END: &str = "\r\n\r\n";

/// 요청 하나를 프레임 문자열로 인코딩함.
#[must_use]
pub fn encode_frame(message: &Value) -> String {
    let body = serde_json::to_string(message).unwrap_or_default();
    format!(
        "{CONTENT_LENGTH_PREFIX}{}\r\n{HEADER_END}{body}",
        body.len()
    )
}

/// 버퍼 앞에서 프레임 하나를 읽고 남은 버퍼를 돌려줌. 완결된 프레임이 없으면 없음.
/// 남는 버퍼를 그대로 넘겨 다음 판 정합.
#[must_use]
pub fn take_frame(buffer: &str) -> Option<(Value, String)> {
    let end = buffer.find(HEADER_END)?;
    let length = buffer[..end]
        .lines()
        .find_map(|line| line.strip_prefix(CONTENT_LENGTH_PREFIX))?
        .trim()
        .parse::<usize>()
        .ok()?;
    let body_start = end + HEADER_END.len();
    let body_end = body_start.checked_add(length)?;
    if buffer.len() < body_end {
        return None;
    }
    let message: Value = serde_json::from_str(&buffer[body_start..body_end]).ok()?;
    Some((message, buffer[body_end..].to_owned()))
}
