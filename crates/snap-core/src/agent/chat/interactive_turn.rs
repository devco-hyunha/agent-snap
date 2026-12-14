//! 대화형 루프 한 턴의 지표 판정. 루프 결과와 취소 여부로만 종류를 가림(판정만, 실행 없음).

use crate::agent::LoopOutcome;
use crate::agent::chat::interactive::TurnOutcomeKind;

/// 한 턴의 종료 결과를 지표 종류로 옮김. 취소가 참이면 결과와 무관하게 취소.
#[must_use]
pub const fn outcome_kind_of(outcome: &LoopOutcome, cancelled: bool) -> TurnOutcomeKind {
    if cancelled {
        return TurnOutcomeKind::Cancelled;
    }
    match outcome {
        LoopOutcome::Answered(_) => TurnOutcomeKind::Answered,
        LoopOutcome::TurnLimit { .. } => TurnOutcomeKind::TurnLimit,
        LoopOutcome::Failed { .. } => TurnOutcomeKind::Failed,
        LoopOutcome::Unsupported { .. } => TurnOutcomeKind::Unsupported,
    }
}

/// 정상 종료일 때만 최종 답에서 생성 토큰 수를 꺼냄.
#[must_use]
pub const fn tokens_of(outcome: &LoopOutcome) -> Option<u64> {
    match outcome {
        LoopOutcome::Answered(answer) => answer.tokens_predicted,
        _ => None,
    }
}
