//! 2단 압축 조립. 1단 잘라내기 → 모자라면 요약 → 제약 재부착 → 지시 재주입 순서.
//! 요약 생성(모델 호출)은 주입한 클로저가 맡고, 여기서는 단계 순서와 판정만 맡음.
//! 원본은 세션 jsonl에 보존되고 여기서는 전송 맥락만 바꿈(결정 71 코어 3).

use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact::limits::PruneLimits;
use crate::agent::chat::compact::prune::prune_old_tool_outputs;
use crate::agent::chat::compact::summary::validate_summary;
use crate::agent::chat::compact::types::CompactFailure;
use crate::agent::chat::compact::types::CompactOutcome;
use crate::agent::types::RecordedMessage;
use crate::agent::types::Role;
use crate::locale::compact::COMPACT_CONSTRAINT_MARKERS;
use crate::session::estimate_prompt_tokens;
use crate::session::redact_text;

/// 2단 압축 파이프라인 결과. 성공 결과나 실패 형태.
pub type PipelineResult = Result<CompactOutcome, CompactFailure>;

/// 2단 압축을 돌림. 1단 잘라내기로 시작하고, 그래도 창 한도를 넘으면 요약 2단을 탄다.
/// `summarize`는 압축 대상 대화만 받아 요약 응답을 돌려주는 주입 클로저(모델 호출은 호출부가 결정).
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
    // 전송 맥락 사본만 만든다. 원본 기록은 건드리지 않고 여기서는 목록과 순서만 유지.
    // 주의: 세션 저장(`append_turn`)은 지금 가리기를 타지 않으므로, 이 전제 위에 선 결론은 아니다.
    // 저장 경로 가리기는 04-3 서버 연동 시 이 지점에 붙인다(`tasks.md` 잔여 절 정본).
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
    // 압축 전송본은 결정 30 가리기를 지난다. 요약 본문에 비밀 조각이 있으면 가린 뒤 판정.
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

/// 메시지 목록의 입력 토큰 추정이 창 한도를 넘지 않는지.
fn fits_window(messages: &[RecordedMessage], context_window: u64) -> bool {
    let texts: Vec<&str> = messages
        .iter()
        .map(|message| message.content.as_str())
        .collect();
    let tokens = estimate_prompt_tokens(&texts);
    tokens <= context_window
}

/// 압축 대상 규모. 백오프 기준점으로 쓰는 메시지 수.
fn target_size(messages: &[RecordedMessage]) -> usize {
    messages.len()
}

/// 시스템(지시) 부분을 뺀 압축 대상 대화만. 요약 파이프라인에 넘기는 대화.
fn old_part(messages: &[RecordedMessage]) -> Vec<RecordedMessage> {
    messages
        .iter()
        .filter(|message| message.role != Role::System)
        .cloned()
        .collect()
}

/// 요약 본문을 어시스턴트 메시지로 실은 한 메시지 목록.
fn summarized_message(summary: &str) -> Vec<RecordedMessage> {
    vec![RecordedMessage::new(Role::Assistant, summary, &[])]
}
