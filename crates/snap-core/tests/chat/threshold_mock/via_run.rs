//! 실행 경유 압축 요구: 임계 도달 대화가 실행 창구를 타고 실제 압축으로 이어가는지.
//! 판정 확인은 `judge` 파일이 맡음.

use snap_core::agent::MessageRecord;
use snap_core::agent::chat::CompactRequest;
use snap_core::agent::chat::CompactRun;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact_due;
use snap_core::agent::chat::run_compact_command;
use snap_core::session::RecordRedactor;

use super::materials::{
    STAGE_ONE_WINDOW, config, conversation, good_summary, push_tool, total_chars,
};

#[test]
fn a_due_conversation_gets_compacted_through_the_run_window() {
    // 임계 도달 대화는 실행 창구를 타고 실제 압축으로 이어감(전송 맥락 분량이 줄어듦).
    let config = config();
    let verdict = compact_due(&conversation(520 * 4), &config);
    assert!(verdict.needed, "the conversation is due for compaction");

    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    for index in 0..4 {
        push_tool(&mut record, &format!("call-{index}"), "나");
    }
    let before_chars = total_chars(&record);
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    // 창을 1단 잘라내기 뒤 안에 들게 잡음. 임계 판정은 통과한 대화라 압축이 실제로 돈다.
    let run = run_compact_command(&mut CompactRequest {
        record: &mut record,
        context_window: STAGE_ONE_WINDOW,
        state: &mut state,
        registry: &mut registry,
        redactor: &redactor,
        instructions: None,
        summarize: &|_| good_summary(),
    });

    match run {
        CompactRun::Done(outcome) => {
            assert!(
                outcome.pruned >= 1,
                "the old tool outputs were pruned through the run window"
            );
            assert!(
                total_chars(&record) < before_chars,
                "the transmitted context got shorter than the original conversation"
            );
        }
        other => panic!("expected a compacted run, got {other:?}"),
    }
}
