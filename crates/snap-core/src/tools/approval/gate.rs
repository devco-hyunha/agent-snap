//! 승인 대기 조립. 승인자 응답·승인 기한·취소를 `select!`로 함께 듣음.
//!
//! 승인자 미주입은 기다리지 않고 `Missing`. 기한 내 응답 없으면 `Expired`. 취소는 `Cancelled`.
//! 응답 값은 `Approval` 한 타입을 그대로 씀. 승인 표식은 `ToolContext`가 호출 단위로 소비함.

use std::time::Duration;

use tokio::select;
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;

use crate::tools::ApprovalFuture;
use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::approval::async_contract::AsyncApprover;
use crate::tools::approval::result::Approval;

/// 승인 대기 한 번의 결과. 응답 값과 확인에 쓰인 동작 단위를 함께 받음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalOutcome {
    /// 승인자 응답 값.
    pub approval: Approval,

    /// 확인에 쓰인 동작 단위.
    pub action: ApprovalAction,
}

/// 승인 대기 한 번. 승인자 응답·승인 기한(`sleep`)·취소를 함께 듣음.
///
/// `approver`가 없으면 future를 만들지 않고 즉시 `Missing`(동작 단위는 그대로)을 돌려줌.
pub async fn await_approval(
    approver: Option<&dyn AsyncApprover>,
    action: ApprovalAction,
    approval_deadline: Duration,
    cancel: CancellationToken,
) -> Approval {
    let Some(approver) = approver else {
        return Approval::Missing;
    };
    let request: ApprovalFuture<'_> = approver.request(action);
    select! {
        response = request => response,
        _ = sleep(approval_deadline) => Approval::Expired,
        _ = cancel.cancelled() => Approval::Cancelled,
    }
}
