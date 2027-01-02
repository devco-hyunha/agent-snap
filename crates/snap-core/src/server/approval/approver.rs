//! 승인자 서버 구현체. 도구 확인 요청을 대기 목록에 올리고 결정·거부·만료를 받음.

use std::sync::Arc;
use std::time::Duration;

use crate::server::approval::approver_wait::wait_decision;
use crate::server::approval::board::ApprovalBoard;
use crate::server::approval::session_allow::is_pattern_allowed;
use crate::server::approval::session_allow::is_session_allowed;
use crate::server::session::interrupt_board::InterruptBoard;
use crate::tools::Approval;
use crate::tools::ApprovalAction;
use crate::tools::ApprovalFuture;
use crate::tools::AsyncApprover;
use crate::tools::QuestionFuture;

/// 대기 중인 승인 요청을 목록에 올리고 결정·거부·만료를 돌려주는 서버 승인자.
pub struct ServerApprover {
    board: Arc<ApprovalBoard>,
    deadline: Duration,
    interrupts: Arc<InterruptBoard>,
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
            if is_session_allowed(&session_id, &action.description)
                || is_pattern_allowed(&action.description)
            {
                return Approval::Approved;
            }
            let Ok(key) = board.try_register(&session_id, &action.description, deadline) else {
                return Approval::Missing;
            };
            wait_decision(&board, &key, deadline, &interrupts, &session_id).await
        })
    }

    /// 질문형 카드를 대기 목록에 등록하고 사용자의 회신 메모를 기다림.
    fn ask_question<'a>(&'a self, question: &'a str) -> QuestionFuture<'a> {
        let board = Arc::clone(&self.board);
        let deadline = self.deadline;
        let interrupts = Arc::clone(&self.interrupts);
        let session_id = self.session_id.clone();
        let prompt = format!("[question] {question}");
        Box::pin(async move {
            let Ok(key) = board.try_register(&session_id, &prompt, deadline) else {
                return None;
            };
            let approval = wait_decision(&board, &key, deadline, &interrupts, &session_id).await;
            if !approval.is_allowed() {
                return None;
            }
            Some(
                board
                    .note_of(&key)
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| "approved".to_owned()),
            )
        })
    }
}
