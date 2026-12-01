//! 글자 형식 응답에서 도구 호출을 찾는 복원 절차.
//! 펜 제거·중괄호 추출·파싱·닫힘 기호 복구는 `arguments`의 기존 사슬을 그대로 씀.
//! 스키마 대조는 `text/schema`에서 부름.

use serde_json::Map;
use serde_json::Value;

use crate::agent::arguments::extract_object;
use crate::agent::arguments::parse_tool_arguments;
use crate::agent::arguments::strip_code_fences;
use crate::agent::text::outcome::TextRestore;
use crate::agent::text::schema::is_valid_arguments;
use crate::agent::types::RecordedToolCall;
use crate::consts::arguments::TOOL_CALL_NAME_KEY;
use crate::consts::arguments::TOOL_CALL_PARAMS_KEY;
use crate::locale::agent::TEXT_PROTOCOL_AMBIGUOUS;
use crate::locale::agent::TEXT_PROTOCOL_NAME_MISSING;
use crate::locale::agent::TEXT_PROTOCOL_SCHEMA_MISMATCH;
use crate::locale::agent::TOOL_NOT_REGISTERED;
use crate::tools::ToolRegistry;

/// 응답 글자에서 도구 호출 하나를 복원함.
/// 호출 객체가 없는 글자는 최종 답으로 봄.
/// 모호·미등록·스키마 불일치는 도구 실행 전에 짧은 오류로 돌려줌.
pub fn restore_text_call(content: &str, registry: &ToolRegistry) -> TextRestore {
    if !content.contains('{') {
        return TextRestore::NoCall;
    }
    let Some(parsed) = parse_tool_arguments(content) else {
        return rejected(TEXT_PROTOCOL_AMBIGUOUS);
    };
    if !parsed.is_object() || has_second_object(content) {
        return rejected(TEXT_PROTOCOL_AMBIGUOUS);
    }
    let Some(name) = call_name(&parsed) else {
        return rejected(TEXT_PROTOCOL_NAME_MISSING);
    };
    let Some(tool) = registry.find(name) else {
        return rejected(&format!("{TOOL_NOT_REGISTERED}: {name}"));
    };
    let arguments = call_arguments(&parsed);
    if !is_valid_arguments(tool, &arguments) {
        return rejected(&format!("{TEXT_PROTOCOL_SCHEMA_MISMATCH}: {name}"));
    }
    let arguments_text = serde_json::to_string(&arguments).unwrap_or_default();
    TextRestore::Restored {
        call: RecordedToolCall::new(None, name, &arguments_text),
    }
}

/// 응답 글자에 호출 객체가 둘 이상 있는지. 모호 판별용.
fn has_second_object(content: &str) -> bool {
    let unfenced = strip_code_fences(content);
    let Some(start) = unfenced.find('{') else {
        return false;
    };
    let first = extract_object(&unfenced[start..]);
    let tail = unfenced.get(start + first.len()..).unwrap_or_default();
    tail.contains('{')
}

/// 호출 이름. `tool` 칸의 문자열만 봄.
fn call_name(parsed: &Value) -> Option<&str> {
    parsed
        .get(TOOL_CALL_NAME_KEY)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// 호출 인자. `params` 칸 값, 없으면 빈 객체.
fn call_arguments(parsed: &Value) -> Value {
    parsed
        .get(TOOL_CALL_PARAMS_KEY)
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()))
}

/// 짧은 오류 결과로 거부 만들기.
fn rejected(reason: &str) -> TextRestore {
    TextRestore::Rejected {
        reason: reason.to_owned(),
    }
}
