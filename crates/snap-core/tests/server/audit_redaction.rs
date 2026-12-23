//! 감사 기록 가리기 확인. 알고 있는 비밀과 어림 비밀 조각이 감사 파일에 남지 않는지 본다.
//! 감사 기록 쓰기(`audit_record.rs`)·자리 확인(`audit_place.rs`)과 책임이 달라 파일로 나눔.

use std::sync::Arc;

use snap_core::config::SecretString;
use snap_core::server::audit::AuditRecorder;
use snap_core::session::RecordRedactor;

use crate::audit_materials::audit_text;
use crate::workspace::workspace;

const SESSION_ID: &str = "sess-audit-redact";

/// 알고 있는 키는 감사 파일에 가린 채로 남음.
#[test]
fn known_secret_does_not_reach_the_audit_file() {
    let ws = workspace();
    let mut redactor = RecordRedactor::new();
    redactor.add_secret(SecretString::new("snap-known-token".to_owned()));
    let recorder = AuditRecorder::new(ws.dir(), SESSION_ID, Arc::new(redactor));

    recorder.record_tool("snap-known-token");

    let text = audit_text(&ws, SESSION_ID);
    assert!(
        !text.contains("snap-known-token"),
        "the known secret does not reach the audit file"
    );
}

/// 어림 비밀 조각도 감사 파일에 남지 않음(기록은 가리기 창구를 거침).
#[test]
fn guessed_secret_fragment_does_not_reach_the_audit_file() {
    let ws = workspace();
    let recorder = AuditRecorder::new(ws.dir(), SESSION_ID, Arc::new(RecordRedactor::new()));

    recorder.record_tool("sk-abcdefghij1234567890abcdef");

    let text = audit_text(&ws, SESSION_ID);
    assert!(
        !text.contains("sk-abcdefghij1234567890abcdef"),
        "the guessed fragment does not reach the audit file"
    );
}

/// 비밀 없는 상태 이름은 가리기를 지나도 그대로 남음.
#[test]
fn plain_state_name_is_kept_as_is() {
    let ws = workspace();
    let mut redactor = RecordRedactor::new();
    redactor.add_secret(SecretString::new("snap-known-token".to_owned()));
    let recorder = AuditRecorder::new(ws.dir(), SESSION_ID, Arc::new(redactor));

    recorder.record_state("language-mix");

    let text = audit_text(&ws, SESSION_ID);
    assert!(
        text.contains("language-mix"),
        "a harmless state name stays readable"
    );
}
