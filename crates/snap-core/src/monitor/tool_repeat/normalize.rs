//! 도구 호출 인자 정규화. 감시체 전용 순수 함수로, 키 비교용 값만 만든다.

use serde_json::Map;
use serde_json::Value;

use crate::monitor::tool_repeat::types::NormalizedCall;

/// 도구 이름과 인자를 정규화 키로 바꾼다. 인자 키는 순서와 무관하게 정렬한다.
pub(super) fn normalize_call(tool_name: &str, arguments: &Value) -> NormalizedCall {
    NormalizedCall {
        name: tool_name.to_owned(),
        arguments: normalize_value(arguments).to_string(),
    }
}

/// 값을 재귀적으로 정규화한다. 객체 키는 정렬, 배열 순서는 유지한다.
fn normalize_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(sorted_map(map)),
        Value::Array(items) => Value::Array(items.iter().map(normalize_value).collect()),
        other => other.clone(),
    }
}

/// 객체 키 순서로 정렬한 새 맵. 중첩 객체도 같은 방식으로 정규화한다.
fn sorted_map(map: &Map<String, Value>) -> Map<String, Value> {
    let mut entries: Vec<(String, Value)> = map
        .iter()
        .map(|(key, value)| (key.clone(), normalize_value(value)))
        .collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    entries.into_iter().collect()
}
