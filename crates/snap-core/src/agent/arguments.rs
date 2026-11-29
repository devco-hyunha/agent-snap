//! 도구 호출 인자 JSON 해석 자리. 파싱과 복구 한 책임만 담음.
//!
//! 복구 순서는 결정 25 4번 래더의 ①~④(글자 제거 → 객체 찾아내기 → 파싱 → 닫힘 기호 1회 복구)까지. ⑤ 스키마 검증·⑥ 모호 시 거부는 03-4 잔여.

use serde_json::Map;
use serde_json::Value;

/// 인자 문자열을 JSON 값으로 해석함. 복구가 실패하면 `None`.
///
/// 빈 문자열은 인자 없는 호출로 보고 빈 객체로 돌려줌.
pub fn parse_tool_arguments(raw: &str) -> Option<Value> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Some(Value::Object(Map::new()));
    }
    if let Some(parsed) = parse_json(trimmed) {
        return Some(parsed);
    }
    let unfenced = strip_code_fences(trimmed);
    if let Some(parsed) = parse_json(unfenced) {
        return Some(parsed);
    }
    let extracted = extract_object(unfenced);
    parse_json(extracted).or_else(|| parse_json(&close_open_braces(extracted)))
}

/// JSON 문자열을 값으로 해석함. 실패는 `None`.
fn parse_json(text: &str) -> Option<Value> {
    serde_json::from_str(text).ok()
}

/// Markdown 코드블럭 둘레를 제거함. 둘레가 없으면 원문 그대로.
fn strip_code_fences(text: &str) -> &str {
    let Some(body) = text.strip_prefix("```") else {
        return text;
    };
    let body = body.strip_prefix("json").unwrap_or(body);
    let Some(cut) = body.rfind("```") else {
        return text;
    };
    body[..cut].trim()
}

/// 첫 `{`부터 대응하는 `}`까지의 부분 문자열을 찾아냄. 찾지 못하면 원문.
fn extract_object(text: &str) -> &str {
    let Some(start) = text.find('{') else {
        return text;
    };
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let bytes = text.as_bytes();
    for (offset, byte) in bytes.iter().enumerate().skip(start) {
        if in_string {
            if escaped {
                escaped = false;
            } else if *byte == b'\\' {
                escaped = true;
            } else if *byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &text[start..=offset];
                }
            }
            _ => {}
        }
    }
    &text[start..]
}

/// 열리지 않은 문자열에 닫힘 기호를 한 번 채워 넣음. 여는 기호가 없으면 원문.
fn close_open_braces(text: &str) -> String {
    if !text.contains('{') || text.trim_end().ends_with('}') {
        return text.to_owned();
    }
    format!("{text}}}")
}
