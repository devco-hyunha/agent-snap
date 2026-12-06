//! 가짜 승인자 재료. 승인 동작을 정하는 골격과 받은 동작 단위를 기록하는 골격만 둠.

use std::sync::Mutex;

use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::ApprovalFuture;
use snap_core::tools::Approver;
use snap_core::tools::AsyncApprover;

/// 항상 승인으로 답하는 비동기 승인자.
pub struct AlwaysApprove;

impl AsyncApprover for AlwaysApprove {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Approved })
    }
}

/// 항상 거부로 답하는 비동기 승인자.
pub struct AlwaysReject;

impl AsyncApprover for AlwaysReject {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Rejected })
    }
}

/// 응답을 보내지 않는 승인자. 승인 기한 확인용.
pub struct NoReply;

impl AsyncApprover for NoReply {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async {
            loop {
                std::future::pending::<Approval>().await;
            }
        })
    }
}

/// 받은 동작 단위를 기록하는 승인자. 승인 요청 기록 확인용.
pub struct RecordingApprover {
    /// 받은 동작 단위 목록. `AsyncApprover`의 `Sync` 초계에 맞춰 잠금 칸으로 받음.
    records: Mutex<Vec<ApprovalAction>>,
}

impl RecordingApprover {
    /// 빈 기록으로 시작.
    pub fn new() -> Self {
        Self {
            records: Mutex::new(Vec::new()),
        }
    }

    /// 받은 동작 단위 목록.
    pub fn records(&self) -> Vec<ApprovalAction> {
        #[allow(clippy::expect_used)]
        {
            self.records
                .lock()
                .expect("test lock stays uncontended")
                .clone()
        }
    }
}

impl AsyncApprover for RecordingApprover {
    fn request(&self, action: ApprovalAction) -> ApprovalFuture<'_> {
        if let Ok(mut records) = self.records.lock() {
            records.push(action);
        }
        Box::pin(async { Approval::Approved })
    }
}

/// 항상 승인으로 답하는 동부 승인자.
pub struct AllowAll;

impl Approver for AllowAll {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Approved
    }
}
