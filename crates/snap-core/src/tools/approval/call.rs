//! 도구 호출 승인 판별·조립. 쓰기 대상 여부·승인 표식·승인자 유무를 보고 결과를 고름.
//!
//! 승인은 호출 단위 소비. 승인 표식을 받은 호출은 승인자를 거치지 않고 한 번만 실행됨.
//! 확인 동작 단위는 `action`이, 거부 사유 문구는 `reason`이 함께 맡음.

use std::time::Duration;

use serde_json::Value;

use crate::tools::approval::action::approval_action;
use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::approval::gate::ApprovalOutcome;
use crate::tools::approval::gate::await_approval;
use crate::tools::approval::result::Approval;
use crate::tools::context::ToolContext;
use crate::tools::tool::Tool;

/// 쓰기·실행 도구의 승인 결과. 쓰기 외는 승인으로 돌려줌.
/// 승인 표식이 있으면 소비하고 승인자를 거치지 않음(호출 단위).
/// 비동기 승인자가 없으면 기다리지 않고 즉시 `Missing`(승인자 미주입·비대화형 거부).
/// 비동기 승인자가 있으면 승인 응답·승인 기한·취소를 함께 듣는 비동기 게이트를 탐.
pub(crate) async fn approval_of(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> ApprovalOutcome {
    if !tool.executes_writes() {
        return ApprovalOutcome {
            approval: Approval::Approved,
            action: empty_action(),
        };
    }
    if context.take_approval_mark() {
        return ApprovalOutcome {
            approval: Approval::Approved,
            action: empty_action(),
        };
    }
    let action = approval_action(tool, arguments, context);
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

/// 확인에 쓰이지 않는 경로가 돌리는 빈 동작 단위.
fn empty_action() -> ApprovalAction {
    ApprovalAction {
        description: String::new(),
        command: String::new(),
        working_dir: String::new(),
    }
}
