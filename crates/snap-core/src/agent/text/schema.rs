//! 글자 형식 복원의 스키마 대조. `required`·`properties`와 인자 값 타입을 견줌.
//! 복원 절차(`restore`)는 글자에서 호출 객체를 찾는 책임만 맡고, 이 파일은 스키마 규칙만 맡음.

use serde_json::Map;
use serde_json::Value;

use crate::tools::Tool;

/// 스키마의 `required`·`properties`와 인자 값 대조.
pub(super) fn is_valid_arguments(tool: &dyn Tool, arguments: &Value) -> bool {
    let Some(schema) = tool.schema().as_object().cloned() else {
        return false;
    };
    let Some(object) = arguments.as_object() else {
        return false;
    };
    has_required(&schema, object) && is_valid_types(&schema, object)
}

/// `required` 목록의 키가 인자에 모두 있는지.
fn has_required(schema: &Map<String, Value>, arguments: &Map<String, Value>) -> bool {
    let Some(required) = schema.get("required").and_then(Value::as_array) else {
        return true;
    };
    required
        .iter()
        .filter_map(Value::as_str)
        .all(|key| arguments.contains_key(key))
}

/// `properties`에 선언된 타입과 인자 값의 타입 대조.
fn is_valid_types(schema: &Map<String, Value>, arguments: &Map<String, Value>) -> bool {
    let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
        return true;
    };
    properties.iter().all(|(key, definition)| {
        let Some(value) = arguments.get(key) else {
            return true;
        };
        definition
            .get("type")
            .map(|types| type_matches(types, value))
            .unwrap_or(true)
    })
}

/// 선언 타입 하나와 값 하나의 대조. 배열 선언은 전부 대조.
fn type_matches(types: &Value, value: &Value) -> bool {
    match types {
        Value::String(declared) => is_declared_type(declared, value),
        Value::Array(list) => list
            .iter()
            .filter_map(Value::as_str)
            .any(|declared| is_declared_type(declared, value)),
        _ => true,
    }
}

/// 선언 타입 이름과 값의 종류 대조.
fn is_declared_type(declared: &str, value: &Value) -> bool {
    match declared {
        "string" => value.is_string(),
        "integer" => value.is_i64() || value.is_u64(),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "null" => value.is_null(),
        _ => true,
    }
}
