//! 승인 콜 조립. 쓰기 판정·표식 소비·동작 단위 조립을 계약대로 돌리고 승인 대기(`wait`)로 넘김.
//!
//! 비동기 승인자가 없으면 기다리지 않고 `Missing`. 승인 표식은 `ToolContext`가 호출 단위로 소비.

use std::time::Duration;

use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::approval::gate::wait::await_approval;
use crate::tools::approval::result::Approval;
use crate::tools::context::ToolContext;

/// 승인 콜 창구 계약. 쓰기 판정·표식 소비 여부·동작 단위 조립.
/// 도구 실행 경로는 도구 표식을 타게 참으로 두고, 훅 승인 게이트는 거짓으로.
pub trait ApprovalCall: Send + Sync {
    /// 쓰기 판정. 참일 때만 승인 대상을 만듦.
    fn executes_writes(&self) -> bool;

    /// 이 판정이 도구 승인 표식(`approval_mark`)을 소비하는지.
    fn consumes_tool_mark(&self) -> bool;

    /// 확인에 실을 동작 단위를 인자에서 조립함.
    fn approval_action(&self, arguments: &serde_json::Value) -> ApprovalAction;
}

/// 승인 게이트 창구 한 번. 쓰기 판정·표식 소비·동작 단위 조립.
///
/// 비동기 승인자가 없으면 기다리지 않고 즉시 `Missing`(승인자 미주입·비대화형 거부).
/// 비동기 승인자가 있으면 승인 응답·승인 기한·취소를 함께 듣는 비동기 게이트(`wait`)탐.
pub(crate) async fn approval_call(
    call: &dyn ApprovalCall,
    arguments: &serde_json::Value,
    context: &ToolContext<'_>,
) -> ApprovalOutcome {
    if !call.executes_writes() {
        return ApprovalOutcome {
            approval: Approval::Approved,
            action: empty_action(),
        };
    }
    if call.consumes_tool_mark() && context.take_approval_mark() {
        return ApprovalOutcome {
            approval: Approval::Approved,
            action: empty_action(),
        };
    }
    let action = call.approval_action(arguments);
    let Some(async_approver) = context.async_approver else {
        return ApprovalOutcome {
            approval: Approval::Missing,
            action,
        };
    };
    let deadline = Duration::from_secs(context.config.agent.approval_deadline);
    let approval = await_approval(
        Some(async_approver),
        action.clone(),
        deadline,
        context.cancel.clone(),
    )
    .await;
    ApprovalOutcome { approval, action }
}

/// 승인 대기 한 번의 결과. 응답 값과 확인에 쓰인 동작 단위를 함께 받음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalOutcome {
    /// 승인자 응답 값.
    pub approval: Approval,

    /// 확인에 쓰인 동작 단위.
    pub action: ApprovalAction,
}

/// 확인에 쓰이지 않는 경로가 돌리는 빈 동작 단위.
fn empty_action() -> ApprovalAction {
    ApprovalAction {
        description: String::new(),
        action_key: String::new(),
        tool_name: String::new(),
        command: String::new(),
        working_dir: String::new(),
    }
}
