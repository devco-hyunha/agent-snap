//! 대화 이어 가기. 조립된 턴 목록을 대화 기록으로 다시 쌓음.
//! 사용자 입력과 어시스턴트 응답을 순서대로 다시 넣는다.

use crate::agent::MessageRecord;
use crate::session::resume::ResumeResult;

/// 이어 가기로 조립한 턴 목록을 대화 기록으로 다시 쌓음.
/// 첫 사용자 입력은 과제 자리로 넣고, 그 뒤 입력·응답을 순서대로 쌓음.
pub fn conversation_of(resumed: &ResumeResult) -> MessageRecord {
    let mut record = MessageRecord::new();
    let mut first_input = true;
    for turn in &resumed.turns {
        if !turn.input.is_empty() {
            if first_input {
                record.start("", None, &turn.input);
                first_input = false;
            } else {
                record.push_text_tool_result(&turn.input);
            }
        }
        if !turn.output.is_empty() {
            record.push_assistant(&turn.output, &[]);
        }
    }
    record
}
