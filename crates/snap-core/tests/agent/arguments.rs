//! 인자 JSON 해석 책임 시험. 정상·깨진 입력·복구 성공·복구 실패만 확인.

use snap_core::agent::parse_tool_arguments;

#[test]
fn parses_plain_object() {
    let parsed = parse_tool_arguments(r#"{"path":"a.txt"}"#);
    assert_eq!(
        parsed,
        Some(serde_json::json!({"path": "a.txt"})),
        "plain object parses as is"
    );
}

#[test]
fn parses_empty_arguments_as_empty_object() {
    let parsed = parse_tool_arguments("   ");
    assert_eq!(
        parsed,
        Some(serde_json::json!({})),
        "empty arguments mean no arguments"
    );
}

#[test]
fn parses_fenced_object() {
    let fenced = "```json\n{\"path\":\"a.txt\"}\n```";
    let parsed = parse_tool_arguments(fenced);
    assert_eq!(
        parsed,
        Some(serde_json::json!({"path": "a.txt"})),
        "code fence wrapper is stripped"
    );
}

#[test]
fn parses_object_inside_text() {
    let wrapped = "호출: {\"path\":\"a.txt\"} 끝";
    let parsed = parse_tool_arguments(wrapped);
    assert_eq!(
        parsed,
        Some(serde_json::json!({"path": "a.txt"})),
        "object is extracted from surrounding text"
    );
}

#[test]
fn recovers_missing_closing_brace_once() {
    let parsed = parse_tool_arguments(r#"{"path":"a.txt""#);
    assert_eq!(
        parsed,
        Some(serde_json::json!({"path": "a.txt"})),
        "one closing brace is added"
    );
}

#[test]
fn returns_none_for_unrecoverable_text() {
    let parsed = parse_tool_arguments(r#"{"path": "a"#);
    assert_eq!(parsed, None, "unterminated string is not recoverable");
}

#[test]
fn returns_none_for_plain_text() {
    let parsed = parse_tool_arguments("path a.txt");
    assert_eq!(parsed, None, "text without object is not recoverable");
}
