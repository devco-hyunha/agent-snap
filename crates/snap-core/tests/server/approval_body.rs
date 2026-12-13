//! 승인 결정 본문 해석 시험. `decision` 한 칸만 받고 그 밖 모양은 거부.

use snap_core::server::approval::body::parse_decision_body;
use snap_core::server::approval::types::BodyError;
use snap_core::server::approval::types::DecisionRequest;

#[test]
fn parse_body_accepts_allow() {
    let request = parse_decision_body(r#"{"decision": "allow"}"#);

    assert_eq!(request, Ok(DecisionRequest::Allow));
}

#[test]
fn parse_body_accepts_deny() {
    let request = parse_decision_body(r#"{"decision": "deny"}"#);

    assert_eq!(request, Ok(DecisionRequest::Deny));
}

#[test]
fn parse_body_rejects_unknown_decision_value() {
    let error = parse_decision_body(r#"{"decision": "maybe"}"#);

    assert_eq!(error, Err(BodyError::InvalidDecision));
}

#[test]
fn parse_body_rejects_missing_decision_field() {
    let error = parse_decision_body(r#"{"other": 1}"#);

    assert_eq!(error, Err(BodyError::Unparsable));
}

#[test]
fn parse_body_rejects_extra_reject_field() {
    // 거부 칸이 값과 함께 오면 결정 값과 섞을 수 없어 거부.
    let error = parse_decision_body(r#"{"decision": "allow", "reject": "yes"}"#);

    assert_eq!(error, Err(BodyError::Unparsable));
}

#[test]
fn parse_body_rejects_non_json_text() {
    let error = parse_decision_body("not-json");

    assert_eq!(error, Err(BodyError::Unparsable));
}

#[test]
fn parse_body_rejects_null_decision() {
    let error = parse_decision_body(r#"{"decision": null}"#);

    assert_eq!(error, Err(BodyError::Unparsable));
}
