//! 웹 쓰기 도구 시험 승인자 재료. 항상 답하는 비동기 승인자 두 개만 둔다.
//! 쓰기 도구 승인 판별은 비동기 승인 계약(`AsyncApprover`)을 타므로 이 계약으로만 답한다.
//! 공용 정본(`../common/approver.rs`)은 동부 승인자라 다른 시험 묶움이 쓰므로 건드리지 않는다.

use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::ApprovalFuture;
use snap_core::tools::AsyncApprover;

/// 항상 승인으로 답하는 비동기 승인자. 승인 통과 경로를 확인할 때 씀.
pub struct AllowAllAsync;

impl AsyncApprover for AllowAllAsync {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Approved })
    }
}

/// 항상 거부로 답하는 비동기 승인자. 승인 거부 경로를 확인할 때 씀.
pub struct RejectAllAsync;

impl AsyncApprover for RejectAllAsync {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Rejected })
    }
}
