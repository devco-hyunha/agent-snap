//! 모델 교체 뒤 처리 조립. 판정→미리 압축→상태 문서→문구 순서로 이어지는 호출 순서만 맡음.
//! 압축 로직은 `compact` 파이프라인, 저장은 `session::write_state`, 문구는 로케일이 정본.

use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact::pipeline::compact_pipeline;
use crate::agent::chat::compact::types::CompactFailure;
use crate::agent::chat::compact::types::CompactOutcome;
use crate::agent::chat::switch::window::precompact_needed;
use crate::agent::chat::switch::window::verdict_for;
use crate::agent::types::RecordedMessage;
use crate::locale::model_switch::SWITCH_PRECOMPACT;
use crate::locale::model_switch::SWITCH_PRECOMPACT_FAILED;
use crate::locale::model_switch::SWITCH_STATE_SAVED;
use crate::locale::model_switch::SWITCH_WINDOW_FITS;
use crate::session::SessionState;

/// 모델 교체 뒤 처리 결과. 압축 실행 여부와 압축 결과, 실패 이유를 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchHandle {
    /// 미리 압축을 실행했는지. 대화가 새 창을 넘지 않았으면 참이 아님.
    pub attempted: bool,

    /// 압축 결과. 실패했거나 실행하지 않았으면 없음.
    pub outcome: Option<CompactOutcome>,

    /// 압축 실패 이유. 실패하지 않았으면 없음.
    pub failure: Option<CompactFailure>,
}

/// 모델 교체 처리. 더 작은 창이고 대화가 새 창을 넘으면 다음 요청 전에 미리 압축함.
/// 요약 생성(모델 호출)은 주입 클로저가 맡고, 여기서는 판정과 호출 순서만 맡음.
pub fn handle_model_switch(
    messages: &[RecordedMessage],
    old_window: u64,
    new_window: u64,
    state: &mut AttemptState,
    registry: &mut ConstraintRegistry,
    current_instructions: Option<&str>,
    summarize: &dyn Fn(&[RecordedMessage]) -> String,
) -> SwitchHandle {
    let verdict = verdict_for(messages, old_window, new_window);
    if !precompact_needed(&verdict) {
        return SwitchHandle {
            attempted: false,
            outcome: None,
            failure: None,
        };
    }
    match compact_pipeline(
        messages,
        new_window,
        state,
        registry,
        current_instructions,
        summarize,
    ) {
        Ok(outcome) => SwitchHandle {
            attempted: true,
            outcome: Some(outcome),
            failure: None,
        },
        Err(failure) => SwitchHandle {
            attempted: true,
            outcome: None,
            failure: Some(failure),
        },
    }
}

/// 상태 문서에 남길 값으로 압축 결과를 옮김. 경계 시점(교체)에만 부름.
#[must_use]
pub fn state_of(
    model_name: &str,
    context_window: u64,
    outcome: Option<&CompactOutcome>,
) -> SessionState {
    SessionState {
        model_name: model_name.to_owned(),
        context_window,
        summary: outcome.map_or_else(String::new, |o| o.summary.clone()),
        constraints: outcome.map_or_else(Vec::new, |o| o.constraints.clone()),
    }
}

/// 교체 처리 결과를 사용자에게 보여 줄 문구 목록. 문구는 로케일 키만 씀.
#[must_use]
pub fn switch_notices(handle: &SwitchHandle, state_saved: bool) -> Vec<String> {
    let mut notices = Vec::new();
    match handle.failure {
        Some(_) => notices.push(SWITCH_PRECOMPACT_FAILED.to_owned()),
        None if handle.attempted => notices.push(SWITCH_PRECOMPACT.to_owned()),
        None => notices.push(SWITCH_WINDOW_FITS.to_owned()),
    }
    if state_saved {
        notices.push(SWITCH_STATE_SAVED.to_owned());
    }
    notices
}
