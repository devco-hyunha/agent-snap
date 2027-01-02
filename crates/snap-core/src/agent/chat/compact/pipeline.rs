//! 2단 압축 조립. 1단 잘라내기 → 요약 → 제약 재부착 → 지시 재주입 순서.
//! 요약 생성은 주입 클로저가 맡고, 원본은 세션 jsonl에 보존.

use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact::limits::PruneLimits;
use crate::agent::chat::compact::pipeline_helpers::fits_window;
use crate::agent::chat::compact::pipeline_helpers::old_part;
use crate::agent::chat::compact::pipeline_helpers::summarized_message;
use crate::agent::chat::compact::pipeline_helpers::target_size;
use crate::agent::chat::compact::prune::prune_old_tool_outputs;
use crate::agent::chat::compact::summary::validate_summary;
use crate::agent::chat::compact::types::CompactFailure;
use crate::agent::chat::compact::types::CompactOutcome;
use crate::agent::types::RecordedMessage;
use crate::agent::types::Role;
use crate::locale::compact::COMPACT_CONSTRAINT_MARKERS;
use crate::session::redact_text;

/// 2단 압축 파이프라인 결과.
pub type PipelineResult = Result<CompactOutcome, CompactFailure>;

/// 2단 압축 실행. 1단 잘라내기 후에도 창 한도를 넘으면 요약 2단 사용.
#[allow(clippy::too_many_arguments)]
pub fn compact_pipeline(
    messages: &[RecordedMessage],
    context_window: u64,
    state: &mut AttemptState,
    registry: &mut ConstraintRegistry,
    current_instructions: Option<&str>,
    summarize: &dyn Fn(&[RecordedMessage]) -> String,
) -> PipelineResult {
    let has_conversation = messages.iter().any(|message| message.role != Role::System);
    if !has_conversation {
        return Err(CompactFailure::NothingToDo);
    }
    registry.collect_from(messages, &COMPACT_CONSTRAINT_MARKERS);
    let hidden: Vec<RecordedMessage> = messages
        .iter()
        .map(|message| RecordedMessage::new(message.role, &message.content, &message.tool_calls))
        .collect();
    let limits = PruneLimits::default();
    let stage_one = prune_old_tool_outputs(&hidden, &limits);
    if fits_window(&stage_one.messages, context_window) {
        return Ok(CompactOutcome {
            pruned: stage_one.pruned,
            summary: String::new(),
            constraints: registry.entries().iter().map(|e| e.text.clone()).collect(),
            rules_reinjected: current_instructions.is_some(),
        });
    }
    let target = target_size(&stage_one.messages);
    if !state.may_retry(target) {
        return Err(CompactFailure::Backoff);
    }
    state.record_attempt(target);
    let old_messages = old_part(&stage_one.messages);
    let summary = summarize(&old_messages);
    if validate_summary(&summary).is_err() {
        return Err(CompactFailure::SummaryInvalid);
    }
    let summary = redact_text(&summary);
    if fits_window(&summarized_message(&summary), context_window) {
        return Ok(CompactOutcome {
            pruned: stage_one.pruned,
            summary,
            constraints: registry.entries().iter().map(|e| e.text.clone()).collect(),
            rules_reinjected: current_instructions.is_some(),
        });
    }
    Err(CompactFailure::StillOver {
        pruned: stage_one.pruned,
    })
}
