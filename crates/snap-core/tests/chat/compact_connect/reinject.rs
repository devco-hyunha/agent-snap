//! 연결 지점 관통 요구: 재주입 판정 시점·재주입 결과.
//! 가리기는 `masking`, 교체 맥락은 `replace`, 실패 보고는 `failure` 파일이 맡음.

use snap_core::agent::MessageRecord;
use snap_core::agent::Role;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact_connect::run_compact;
use snap_core::session::RecordRedactor;

use super::materials::{BIG_WINDOW, good_summary};

#[test]
fn reinjection_is_evaluated_before_the_pipeline_runs() {
    // 지시 텍스트가 없는 요청은 재주입이 필요(판정은 호출 전에 평가됨).
    // 1단만으로도 창 안에 드는 큰 창으로 돌려 재주입 표시를 확인(요약 단은 별도 시험이 커버).
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    record.push_text_tool_result("짧은 대화");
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

    match result {
        Ok(outcome) => assert!(
            outcome.reinjected,
            "a request without instructions is marked for reinjection"
        ),
        other => panic!("expected a compacted outcome, got {other:?}"),
    }
}

#[test]
fn reinjected_instructions_reach_the_replaced_context() {
    // 지시 텍스트가 없으면 재주입: 압축 뒤 전송 맥락에 지시 텍스트가 다시 실림.
    // 재주입 텍스트는 기록 안의 시스템 행(규범·과제)에서 오므로, 교체 뒤 시스템 행에 그 본문이 남는지 확인.
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    record.push_text_tool_result("짧은 대화");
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
    assert!(outcome.reinjected, "the result reports reinjection");
    assert!(
        record
            .messages()
            .iter()
            .any(|message| { message.role == Role::System && message.content.contains("규범") }),
        "the reinjected instructions reach the replaced context"
    );
}
