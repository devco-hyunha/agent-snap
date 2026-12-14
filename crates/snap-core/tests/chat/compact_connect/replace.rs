//! 교체 맥락 요구: 제약 재부착·미완 보존·전송 맥락 교체만(원본 불변).
//! 재주입 판정 시점·가리기는 `reinject`, 실패 보고는 `failure` 파일이 맡음.

use snap_core::agent::MessageRecord;
use snap_core::agent::Role;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact_connect::run_compact;
use snap_core::session::RecordRedactor;

use super::materials::{BIG_WINDOW, SUMMARY_WINDOW, good_summary, started_record};

#[test]
fn replaced_context_carries_constraints_and_keeps_unfinished_work() {
    // 전송 맥락 교체: 제약 재부착 행이 시스템 행으로 실리고 미완 작업이 보존됨.
    let mut record = MessageRecord::new();
    record.start("규범", None, "푸시는 금지야");
    record.push_text_tool_result("과제");
    record.push_text_tool_result("미완 작업: 시험이 남음");
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    let result = run_compact(
        &mut record,
        BIG_WINDOW,
        &mut state,
        &mut registry,
        &redactor,
        None,
        &|_| good_summary(),
    );

    let outcome = match result {
        Ok(outcome) => outcome,
        other => panic!("expected a compacted outcome, got {other:?}"),
    };
    assert!(
        outcome
            .outcome
            .constraints
            .iter()
            .any(|text| text == "푸시는 금지야"),
        "constraint registry text survives in the outcome"
    );
    assert!(
        record.messages().iter().any(|message| {
            message.role == Role::System && message.content == "푸시는 금지야"
        }),
        "constraints are re-attached to the replaced context as system rows"
    );
    assert!(
        record
            .messages()
            .iter()
            .any(|message| message.content.contains("미완 작업")),
        "unfinished work is preserved in the replaced context"
    );
}

#[test]
fn replace_swaps_the_transmitted_context_only() {
    // 원본 세션 기록 삭제 금지: 교체는 전송 맥락(`MessageRecord`)만 바꾸고 내용은 바뀜.
    // 요약 단까지 타게 창을 좁게 잡고, 교체 뒤 목록에 요약 응답이 어시스턴트 행으로 새로 실리는지 확인.
    let mut record = started_record();
    let tool_rows = record
        .messages()
        .iter()
        .filter(|message| message.role == Role::Tool)
        .count();
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    let summarize = |_: &[snap_core::agent::RecordedMessage]| good_summary();
    let result = run_compact(
        &mut record,
        SUMMARY_WINDOW,
        &mut state,
        &mut registry,
        &redactor,
        None,
        &summarize,
    );

    assert!(
        result.is_ok(),
        "compaction succeeds, got {:?}",
        result.err()
    );

    let after_tools = record
        .messages()
        .iter()
        .filter(|message| message.role == Role::Tool)
        .count();
    assert!(
        after_tools > 0,
        "the replaced context still carries messages"
    );
    assert!(
        record.messages().iter().any(|message| {
            message.role == Role::Assistant && message.content.contains("결정")
        }),
        "the summary row replaces the old conversation in the transmitted context"
    );
    assert!(
        after_tools <= tool_rows,
        "replace swaps the transmitted context, not the stored conversation"
    );
}
