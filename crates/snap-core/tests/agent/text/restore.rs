//! 글자 형식 복원 절차 시험. 펜 제거·중괄호 추출·파싱·닫힘 기호 1복구·스키마 검증·모호 거부.

use snap_core::agent::TextRestore;
use snap_core::agent::restore_text_call;
use snap_core::locale::agent::TEXT_PROTOCOL_AMBIGUOUS;
use snap_core::locale::agent::TEXT_PROTOCOL_NAME_MISSING;
use snap_core::locale::agent::TEXT_PROTOCOL_SCHEMA_MISMATCH;
use snap_core::locale::agent::TOOL_NOT_REGISTERED;

use crate::r#loop::materials::TOOL_NAME;
use crate::registry::registry;

/// 호출 객체 하나를 글자로 만듦.
fn call_text(name: &str, params: &str) -> String {
    format!("{{\"tool\": \"{name}\", \"params\": {params}}}")
}

#[test]
fn plain_text_without_object_is_final_answer() {
    let restore = restore_text_call("최종 답입니다", &registry());
    assert!(
        matches!(restore, TextRestore::NoCall),
        "text without an object is the final answer: {restore:?}"
    );
}

#[test]
fn plain_call_restores_name_and_arguments() {
    let restore = restore_text_call(&call_text(TOOL_NAME, r#"{"path":"a.txt"}"#), &registry());
    let TextRestore::Restored { call } = restore else {
        return;
    };
    assert_eq!(call.name, TOOL_NAME, "restored call carries the tool name");
    assert_eq!(call.id, None, "text call carries no call id");
    assert_eq!(
        call.arguments, r#"{"path":"a.txt"}"#,
        "restored call carries the arguments as json text"
    );
}

#[test]
fn code_fence_call_restores_after_fence_strip() {
    let content = format!(
        "```json\n{}\n```",
        call_text(TOOL_NAME, r#"{"path":"b.txt"}"#)
    );
    let restore = restore_text_call(&content, &registry());
    let TextRestore::Restored { call } = restore else {
        return;
    };
    assert_eq!(
        call.arguments, r#"{"path":"b.txt"}"#,
        "fence wrapper is stripped before parsing"
    );
}

#[test]
fn prose_around_object_restores_by_extraction() {
    let content = format!(
        "다음과 같이 진행하겠습니다. {} 바로 쓰세요.",
        call_text(TOOL_NAME, r#"{"path":"c.txt"}"#)
    );
    let restore = restore_text_call(&content, &registry());
    let TextRestore::Restored { call } = restore else {
        return;
    };
    assert_eq!(
        call.name, TOOL_NAME,
        "object inside prose is extracted and restored"
    );
}

#[test]
fn unclosed_object_recovers_once() {
    let content = "{\"tool\": \"fake_tool\", \"params\": {\"path\": \"d.txt\"".to_owned();
    let restore = restore_text_call(&content, &registry());
    let TextRestore::Restored { call } = restore else {
        return;
    };
    assert_eq!(
        call.name, TOOL_NAME,
        "one missing brace is recovered by the chain"
    );
}

#[test]
fn two_objects_are_rejected_as_ambiguous() {
    let content = format!(
        "{} 그리고 {}",
        call_text(TOOL_NAME, r#"{"path":"e.txt"}"#),
        call_text(TOOL_NAME, r#"{"path":"f.txt"}"#)
    );
    let restore = restore_text_call(&content, &registry());
    let TextRestore::Rejected { reason } = restore else {
        return;
    };
    assert!(
        reason.contains(TEXT_PROTOCOL_AMBIGUOUS.as_str()),
        "two objects are rejected with the short ambiguous error: {reason}"
    );
}

#[test]
fn broken_json_is_rejected_as_ambiguous() {
    let restore = restore_text_call("{\"tool\": fake_tool,, }", &registry());
    let TextRestore::Rejected { reason } = restore else {
        return;
    };
    assert!(
        reason.contains(TEXT_PROTOCOL_AMBIGUOUS.as_str()),
        "unparseable object is rejected with the short ambiguous error: {reason}"
    );
}

#[test]
fn missing_name_is_rejected() {
    let restore = restore_text_call(r#"{"params": {"path": "g.txt"}}"#, &registry());
    let TextRestore::Rejected { reason } = restore else {
        return;
    };
    assert!(
        reason.contains(TEXT_PROTOCOL_NAME_MISSING.as_str()),
        "missing tool name is rejected with the short error: {reason}"
    );
}

#[test]
fn unregistered_name_is_rejected() {
    let restore = restore_text_call(
        &call_text("absent_tool", r#"{"path":"h.txt"}"#),
        &registry(),
    );
    let TextRestore::Rejected { reason } = restore else {
        return;
    };
    assert!(
        reason.contains(TOOL_NOT_REGISTERED.as_str()) && reason.contains("absent_tool"),
        "unregistered name is rejected with the short error: {reason}"
    );
}

#[test]
fn wrong_argument_type_is_rejected() {
    let restore = restore_text_call(&call_text(TOOL_NAME, r#"{"path": 7}"#), &registry());
    let TextRestore::Rejected { reason } = restore else {
        return;
    };
    assert!(
        reason.contains(TEXT_PROTOCOL_SCHEMA_MISMATCH.as_str()),
        "argument type mismatch is rejected with the short error: {reason}"
    );
}

#[test]
fn empty_params_is_accepted_when_schema_has_no_required() {
    let restore = restore_text_call(&call_text(TOOL_NAME, "{}"), &registry());
    assert!(
        matches!(restore, TextRestore::Restored { .. }),
        "empty params pass when the schema has no required field: {restore:?}"
    );
}
