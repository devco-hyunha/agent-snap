//! 훅 시험의 가짜 승인자 재료. 승인·거부·무응답 답을 고정함.

use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::ApprovalFuture;
use snap_core::tools::AsyncApprover;

/// 항상 승인으로 답하는 가짜 비동기 승인자. 승인 게이트 통과 확인에 씀.
pub struct AlwaysApproveAsync;

impl AsyncApprover for AlwaysApproveAsync {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Approved })
    }
}

/// 곧바로 거부하는 가짜 비동기 승인자. 승인 게이트 거부 확인에 씀.
pub struct AlwaysRejectAsync;

impl AsyncApprover for AlwaysRejectAsync {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Rejected })
    }
}

/// 아무것도 답하지 않는 가짜 비동기 승인자. 타임아웃 거부 확인에 씀.
pub struct NoReplyAsync;

impl AsyncApprover for NoReplyAsync {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(std::future::pending())
    }
}

/// 승인을 주지 않는 동기 승인자(컨텍스트 칸 채움용).
pub struct NeverApprove;

impl snap_core::tools::Approver for NeverApprove {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Missing
    }
}
