//! 실행 창구 요구: 실행 창구가 압축 연결을 실제로 부르고 결과를 이유 종류로 보고하는지.
//! 알림 문구 로케일 키 요구는 `notices` 파일이 맡음.

use snap_core::agent::MessageRecord;
use snap_core::agent::chat::CompactConnectFailure;
use snap_core::agent::chat::CompactRun;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::run_compact_command;
use snap_core::session::RecordRedactor;

use super::materials::summarizing_request;

#[test]
fn the_run_window_calls_the_compact_connection() {
    // 실행 창구가 압축 연결을 실제로 부르는지: 재료가 있으면 압축이 돌고 결과가 온다.
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    record.push_text_tool_result("긴 대화 이어감");
    record.push_text_tool_result(&"다".repeat(2000));
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    let run = run_compact_command(&mut summarizing_request(
        &mut record,
        &mut state,
        &mut registry,
        &redactor,
    ));

    match run {
        CompactRun::Done(outcome) => {
            assert!(
                !outcome.outcome.summary.is_empty(),
                "the summarizer stage actually ran"
            );
            assert!(
                outcome.reinjected,
                "a request without instructions is marked for reinjection"
            );
        }
        other => panic!("expected a compacted run, got {other:?}"),
    }
}

#[test]
fn an_empty_conversation_is_reported_as_a_failure() {
    // 실행 창구가 실패를 이유 종류로 보고하는지: 대화가 없으면 줄일 것이 없다.
    let mut record = MessageRecord::new();
    record.append_system_notice("규범만 있는 대화");
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    let run = run_compact_command(&mut summarizing_request(
        &mut record,
        &mut state,
        &mut registry,
        &redactor,
    ));

    assert!(
        matches!(run, CompactRun::Failed(CompactConnectFailure::NothingToDo)),
        "a system-only conversation has nothing to compact, got {run:?}"
    );
}

#[test]
fn notices_of_a_failed_run_carry_the_failure_reason() {
    // 실행 결과→문구 조립: 실패 결과도 같은 창구로 문구 목록이 나온다.
    let mut record = MessageRecord::new();
    record.append_system_notice("규범만 있는 대화");
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    let run = run_compact_command(&mut summarizing_request(
        &mut record,
        &mut state,
        &mut registry,
        &redactor,
    ));

    let notices = snap_core::agent::chat::compact_result_notices(&run);

    assert_eq!(notices.len(), 1, "one notice line per failure");
    assert!(
        notices[0].contains(snap_core::locale::compact::COMPACT_NOTHING_TO_DO.as_str()),
        "the failure reason text is shown"
    );
}
