//! 대화형 루프 한 턴 실행 조립. 지시 갱신 → 루프 호출 → 지표 기록의 호출 순서만 맡음.
//! 판정·실행 로직은 정본 모듈(`AgentLoop`·`instruction_connect`·`interactive_turn`)이 맡고 여기서는 잇기만 함.

use crate::agent::AgentLoop;
use crate::agent::LoopOutcome;
use crate::agent::LoopRequest;
use crate::agent::chat::LoopState;
use crate::agent::chat::TurnCancel;
use crate::agent::chat::TurnMetric;
use crate::agent::chat::instruction_connect::refresh_instructions;
use crate::agent::chat::interactive::outcome_kind_of;
use crate::agent::chat::interactive::tokens_of;
use crate::llm::LlmClient;

/// 한 턴 재료. 지시 갱신에 쓸 작업 폴더와 토글 결과만 담음.
#[derive(Debug, Clone, Copy)]
pub struct TurnContext<'a> {
    /// 지시 파일을 읽을 작업 폴더.
    pub working_dir: &'a std::path::Path,

    /// 지시 색인 켜짐 여부(2층 토글 결과, `toggle_connect` 정본).
    pub instructions_enabled: bool,

    /// 세션 강제 토글(없으면 파일 기본값).
    pub session_override: Option<bool>,
}

/// 한 턴을 돌림. 지시를 갱신하고 루프를 부른 뒤 결과를 지표로 기록함.
/// 표시(스트림 조각 보여 주기)는 `display` 재료가 담긴 결과로 호출부가 보여 줌.
pub async fn run_turn<C>(
    state: &mut LoopState,
    loop_window: &AgentLoop<'_, C>,
    request: &LoopRequest,
    context: TurnContext<'_>,
    cancel: &TurnCancel,
) -> LoopOutcome
where
    C: LlmClient,
{
    // 요청 경계 지시 갱신(`instruction_connect` 정본).
    let _instructions = refresh_instructions(
        &mut state.instructions,
        context.working_dir,
        context.instructions_enabled,
        context.session_override,
    );
    // 루프 호출(상한·형식 판정은 `AgentLoop` 정본).
    let outcome = loop_window.run(request, cancel.token().clone()).await;
    // 턴 지표 기록(종류 판정·토큰 꺼내기는 `interactive_turn` 정본).
    state.metrics.record(TurnMetric {
        model_name: request.model_id.clone(),
        tokens_predicted: tokens_of(&outcome),
        outcome: outcome_kind_of(&outcome, cancel.is_cancelled()),
    });
    outcome
}
