//! 이전 턴 이력 자동 압축 공용 헬퍼. 서버 턴과 대화형 CLI가 같은 창 보호 경로를 씀.
//! 창 한도 안이면 비용 0으로 그대로 반환하고, 임계 도달 시 정본 압축 파이프라인을 호출함.

use crate::agent::MessageRecord;
use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact::fallback::template_summary_of;
use crate::agent::chat::compact::history_fit::fit_turns_to_window;
use crate::agent::chat::compact::history_fit::rebuild_turns;
use crate::agent::chat::compact::run::CompactRequest;
use crate::agent::chat::compact::run::CompactRun;
use crate::agent::chat::compact::run::compact_result_notices;
use crate::agent::chat::compact::run::run_compact_command;
use crate::agent::chat::threshold::threshold_of;
use crate::agent::chat::threshold::threshold_reached;
use crate::config::types::Config;
use crate::session::RecordRedactor;

/// 이전 턴 이력이 모델 창 임계치에 도달했을 때만 정본 압축 파이프라인으로 줄임.
/// 한도 안이거나 이력이 비어 있으면 원본을 그대로 돌려줌.
#[must_use]
pub fn compact_prior_turns(
    prior_turns: Vec<(String, String)>,
    config: &Config,
    context_window: u64,
    current_instructions: Option<&str>,
) -> (Vec<(String, String)>, Vec<String>) {
    if prior_turns.is_empty() {
        return (prior_turns, Vec::new());
    }
    let record = record_from_turns(&prior_turns);
    let verdict = threshold_reached(record.messages(), context_window, &threshold_of(config));
    if !verdict.needed {
        return (prior_turns, Vec::new());
    }
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let target = verdict.effective_limit.min(context_window);
    compact_session_turns(
        prior_turns,
        target,
        context_window,
        &mut state,
        &mut registry,
        current_instructions,
    )
}

/// 세션 대화 이력을 지정 창 한도에 맞춰 정본 압축 파이프라인으로 줄임.
/// `/compact` 수동 실행과 자동 보호가 같은 실행 경로를 공유함.
pub fn compact_session_turns(
    prior_turns: Vec<(String, String)>,
    target_window: u64,
    hard_window: u64,
    state: &mut AttemptState,
    registry: &mut ConstraintRegistry,
    current_instructions: Option<&str>,
) -> (Vec<(String, String)>, Vec<String>) {
    let summary_of = |messages: &[crate::agent::types::RecordedMessage]| {
        template_summary_of(messages, target_window)
    };
    compact_session_turns_with(
        prior_turns,
        target_window,
        hard_window,
        state,
        registry,
        current_instructions,
        &summary_of,
    )
}

/// 요약 생성 클로저를 외부에서 주입받아 세션 대화 이력을 압축함.
pub fn compact_session_turns_with(
    prior_turns: Vec<(String, String)>,
    target_window: u64,
    hard_window: u64,
    state: &mut AttemptState,
    registry: &mut ConstraintRegistry,
    current_instructions: Option<&str>,
    summarize: &dyn Fn(&[crate::agent::types::RecordedMessage]) -> String,
) -> (Vec<(String, String)>, Vec<String>) {
    let mut record = record_from_turns(&prior_turns);
    let redactor = RecordRedactor::new();
    let mut request = CompactRequest {
        record: &mut record,
        context_window: target_window,
        state,
        registry,
        redactor: &redactor,
        instructions: current_instructions,
        summarize,
    };
    let run = run_compact_command(&mut request);
    let notices = compact_result_notices(&run);
    let next_turns = match &run {
        CompactRun::Done(outcome) if !outcome.outcome.summary.is_empty() => rebuild_turns(
            &prior_turns,
            &outcome.outcome.constraints,
            &outcome.outcome.summary,
            hard_window,
        ),
        _ => fit_turns_to_window(prior_turns, hard_window),
    };
    (next_turns, notices)
}

/// `(입력, 응답)` 턴 목록을 `MessageRecord`로 옮김.
#[must_use]
pub fn record_from_turns(turns: &[(String, String)]) -> MessageRecord {
    let mut record = MessageRecord::new();
    for (input, output) in turns {
        if !input.is_empty() {
            record.push_text_tool_result(input);
        }
        if !output.is_empty() {
            record.push_assistant(output, &[]);
        }
    }
    record
}
