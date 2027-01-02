//! 턴 결과 콘솔 표시. 답 본문·실패 이유·취소·턴 끝 지표 요약을 보여 줌.

use snap_core::agent::LoopOutcome;
use snap_core::agent::chat::TurnCancel;
use snap_core::agent::chat::fill;
use snap_core::agent::chat::interactive::TurnEndDisplay;
use snap_core::locale::interactive::CHAT_TURN_FAILED;

/// 턴 결과를 보여 줌. 실패는 로케일 키에 이유를 슬롯 채움, 정상은 최종 답 본문,
/// 상한 도달은 표시 없음. 취소가 일어났으면 취소 문구를 보여 줌.
pub fn show_outcome(outcome: &LoopOutcome, cancel: &TurnCancel) {
    match outcome {
        LoopOutcome::Answered(answered) => println!("{}", answered.content),
        LoopOutcome::Failed { error, .. } => {
            println!("{}", fill(CHAT_TURN_FAILED.as_str(), &[&error.to_string()]));
        }
        LoopOutcome::Unsupported { error, .. } => {
            println!("{}", fill(CHAT_TURN_FAILED.as_str(), &[&error.to_string()]));
        }
        LoopOutcome::TurnLimit { .. } => {}
    }
    if cancel.is_cancelled() {
        println!("{}", cancel.notice());
    }
}

/// 턴 끝 표시를 보여 줌. 상태 라인·지표 요약은 코어 정본이 창 한도·임계까지 채워 만듦.
pub fn show_turn_end(display: &TurnEndDisplay) {
    if !display.status.is_empty() {
        println!("{}", display.status);
    }
    if !display.metric_notice.is_empty() {
        println!("{}", display.metric_notice);
    }
}
