//! 입력 가리기 요구: 압축 입력 1차 가리기가 파이프라인 앞에서 동작하는지.
//! 재주입은 `reinject`, 교체 맥락은 `replace`, 실패 보고는 `failure` 파일이 맡음.

use snap_core::agent::MessageRecord;
use snap_core::agent::RecordedMessage;
use snap_core::agent::chat::CompactConnectFailure;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact_connect::run_compact;
use snap_core::config::SecretString;
use snap_core::session::RecordRedactor;

use super::materials::{TINY_WINDOW, good_summary, push_tool};

#[test]
fn secrets_are_masked_before_the_pipeline_sees_the_input() {
    // 압축 입력 1차 가리기: 알고 있는 키가 대화에 있으면 파이프라인에 도착하기 전에 가려짐.
    let mut redactor = RecordRedactor::new();
    redactor.add_secret(SecretString::new("sk-abcdefghij1234567890".to_owned()));
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    let body = "나".repeat(3000);
    push_tool(
        &mut record,
        "call-0",
        &format!("{body}\n키는 sk-abcdefghij1234567890 이야"),
    );
    record.push_text_tool_result("후속 질문");
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();

    let seen: std::cell::RefCell<Vec<RecordedMessage>> = std::cell::RefCell::new(Vec::new());
    let summarize = |old: &[RecordedMessage]| {
        seen.borrow_mut().extend_from_slice(old);
        good_summary()
    };

    let result = run_compact(
        &mut record,
        TINY_WINDOW,
        &mut state,
        &mut registry,
        &redactor,
        None,
        &summarize,
    );
    assert_eq!(
        result,
        Err(CompactConnectFailure::StillOver),
        "the tiny window drives the summarizer branch"
    );

    let conversations = seen.borrow();
    assert!(
        !conversations.is_empty(),
        "the summarizer receives the conversation"
    );
    assert!(
        conversations
            .iter()
            .all(|message| !message.content.contains("sk-abcdefghij1234567890")),
        "known secrets never reach the pipeline in plain text"
    );
}
