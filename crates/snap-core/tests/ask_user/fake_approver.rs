//! `ask_user` 시험의 비동기 승인자 재료. 대화형 판정을 정하는 가짜 승인자만 둔다.

use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::ApprovalFuture;
use snap_core::tools::AsyncApprover;

/// 항상 승인으로 답하는 가짜 비동기 승인자. 대화형 경로 통과 확인에 씀.
pub struct AlwaysApproveAsync;

impl AsyncApprover for AlwaysApproveAsync {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Approved })
    }
}
