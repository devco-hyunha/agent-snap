//! 승인 대기·만료·취소 폴링 루프.

use std::time::Duration;

use tokio::time::Instant;
use tokio::time::sleep;

use crate::server::approval::board::ApprovalBoard;
use crate::server::approval::entry::EntryState;
use crate::server::session::interrupt_board::InterruptBoard;
use crate::tools::Approval;

/// 결정 확인 주기.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// 결정이 확정될 때까지 열쇠를 주기로 확인하고 만료 시 거부, interrupt 시 취소로 끝냄.
pub(super) async fn wait_decision(
    board: &ApprovalBoard,
    key: &str,
    deadline: Duration,
    interrupts: &InterruptBoard,
    session_id: &str,
) -> Approval {
    let until = Instant::now() + deadline;
    loop {
        if Instant::now() >= until {
            let _ = board.decide(key, Approval::Rejected);
            return Approval::Rejected;
        }
        match board.state_of(key) {
            Some(EntryState::Decided(approval)) => return approval,
            Some(EntryState::Waiting) => {
                if interrupts.halted_of(session_id) {
                    return Approval::Cancelled;
                }
                sleep(POLL_INTERVAL).await;
            }
            None => return Approval::Rejected,
        }
    }
}
