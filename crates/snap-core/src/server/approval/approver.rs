//! 승인자 서버 구현체. 도구 확인 요청을 대기 목록에 올리고 결정·거부·만료를 받음.
//! 승인 판정·규칙 테이블은 복사하지 않고 코어 `tools/approval/` 정본만 씀(만료=거부는 계승).
//! interrupt로 멈춘 세션의 대기 건은 결정을 안 받고 `Cancelled`로 끝냄.

use std::sync::Arc;
use std::time::Duration;

use tokio::time::Instant;
use tokio::time::sleep;

use crate::server::approval::board::ApprovalBoard;
use crate::server::approval::entry::EntryState;
use crate::server::session::interrupt_board::InterruptBoard;
use crate::tools::Approval;
use crate::tools::ApprovalAction;
use crate::tools::ApprovalFuture;
use crate::tools::AsyncApprover;

/// 결정 확인 주기. 기한 안에 결정이 오는지 이 간격으로 확인함.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// 대기 중인 승인 요청을 목록에 올리고 결정·거부·만료를 돌려주는 서버 승인자.
pub struct ServerApprover {
    /// 대기 목록 창구. 열쇠를 읽고 결정을 정함.
    board: Arc<ApprovalBoard>,

    /// 승인 기한. 등록 시각에 이 시간을 더해 만료 시각을 정함.
    deadline: Duration,

    /// 세션별 interrupt 표시 자리. 대기 중 interrupt 표시를 이 자리에 이 실행의 세션 ID로 읽음.
    interrupts: Arc<InterruptBoard>,

    /// 이 실행의 세션 ID. 대기 건에 실어 세션 단위 회신이 자기 건만 고르게 함.
    session_id: String,
}

impl ServerApprover {
    /// 대기 목록·승인 기한·interrupt 표시 자리·세션 ID로 서버 승인자를 만듦.
    #[must_use]
    pub const fn new(
        board: Arc<ApprovalBoard>,
        deadline: Duration,
        interrupts: Arc<InterruptBoard>,
        session_id: String,
    ) -> Self {
        Self {
            board,
            deadline,
            interrupts,
            session_id,
        }
    }
}

impl AsyncApprover for ServerApprover {
    /// 확인 요청을 대기 목록에 올리고 결정·거부·만료를 받음.
    fn request(&self, action: ApprovalAction) -> ApprovalFuture<'_> {
        let board = Arc::clone(&self.board);
        let deadline = self.deadline;
        let interrupts = Arc::clone(&self.interrupts);
        let session_id = self.session_id.clone();
        Box::pin(async move {
            let Ok(key) = board.try_register(&session_id, &action.description, deadline) else {
                // 한도 초과: 승인자를 못 물림. 거부로 받음.
                return Approval::Missing;
            };
            wait_decision(&board, &key, deadline, &interrupts, &session_id).await
        })
    }
}

/// 결정·만료·취소 대기. 결정이 확정될 때까지 열쇠를 주기로 확인하고,
/// 만료 시각이 지나면 거부로, interrupt 표시가 서면 취소로 끝냄.
async fn wait_decision(
    board: &ApprovalBoard,
    key: &str,
    deadline: Duration,
    interrupts: &InterruptBoard,
    session_id: &str,
) -> Approval {
    let until = Instant::now() + deadline;
    loop {
        if Instant::now() >= until {
            // 만료=거부. 새 만료 상태를 쓰지 않음. 이미 결정된 건이면 무시.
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
