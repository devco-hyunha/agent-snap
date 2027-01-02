//! 루프 왕복 하나분 조립. `tools` 배열 왕복과 글자 왕복, 최종 답 결과.
//! 루프 흐름(라운드·상한·형식 전이·전송)은 `run.rs`가 맡고, 이 파일은 왕복 동작만 맡음.

use crate::agent::fallback::FallbackPoint;
use crate::agent::format::FormatState;
use crate::agent::loop_record::record_assistant;
use crate::agent::loop_record::record_text_assistant;
use crate::agent::loop_record::record_tool_results;
use crate::agent::outcome::LoopAnswer;
use crate::agent::outcome::LoopOutcome;
use crate::agent::record::MessageRecord;
use crate::agent::text::TextRestore;
use crate::agent::text::restore_text_call;
use crate::llm::Delta;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;

/// `tools` 배열 왕복 하나분. 호출 없으면 텍스트 후보로 답, 있으면 결과 쌓기.
pub(super) async fn openai_round(
    record: &mut MessageRecord,
    delta: &Delta,
    state: &mut FormatState,
    round: u32,
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
) -> Option<LoopOutcome> {
    let calls = record_assistant(record, delta);
    if calls.is_empty() {
        state.mark_text_candidate(round);
        return Some(answer(record, delta, state));
    }
    state.mark_tool_call();
    record_tool_results(record, &calls, registry, context, false).await;
    None
}

/// 글자 왕복 하나분. 어시스턴트 줄을 쌓고 복원 결과로 계속 여부 또는 답을 고름.
/// 어시스턴트 줄은 호출 목록 없이 내용만 담고, 도구 결과는 `role: user`로 붙임.
pub(super) async fn text_round(
    record: &mut MessageRecord,
    delta: &Delta,
    state: &mut FormatState,
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
) -> Option<LoopOutcome> {
    record_text_assistant(record, &delta.content);
    match restore_text_call(&delta.content, registry) {
        TextRestore::NoCall => Some(answer(record, delta, state)),
        TextRestore::Rejected { reason } => {
            record.push_text_tool_result(&reason);
            None
        }
        TextRestore::Restored { call } => {
            let calls = [call];
            record_tool_results(record, &calls, registry, context, true).await;
            None
        }
    }
}

/// 최종 답 결과. 마지막 델타의 종료 이유·생성 토큰 수를 함께 담음.
fn answer(record: &MessageRecord, delta: &Delta, state: &FormatState) -> LoopOutcome {
    LoopOutcome::Answered(LoopAnswer {
        content: delta.content.clone(),
        fallback: Some(FallbackPoint::NoToolCallText),
        record: record.clone(),
        switches: state.switches().to_vec(),
        finish_reason: delta.finish_reason.clone(),
        tokens_predicted: delta
            .usage
            .as_ref()
            .and_then(|usage| usage.completion_tokens),
        cached_tokens: delta.usage.as_ref().and_then(|usage| usage.cached_tokens),
    })
}
