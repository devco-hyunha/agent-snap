//! 도구 호출 승인 판별·조립. 쓰기 대상 여부·승인 표식·승인자 유무를 보고 결과를 고름.
//!
//! 승인은 호출 단위 소비. 승인 표식을 받은 호출은 승인자를 거치지 않고 한 번만 실행됨.
//! 거부 결과의 사유 문구와 확인 요청 동작 단위 조립을 함께 맡음.

use std::time::Duration;

use serde_json::Value;

use crate::consts::arguments::COMMAND_KEY;
use crate::consts::arguments::WORKING_DIR_KEY;
use crate::locale::run::APPROVAL_ACTION_COMMAND;
use crate::locale::run::APPROVAL_CANCELLED;
use crate::locale::run::APPROVAL_EXPIRED;
use crate::locale::run::APPROVAL_MISSING;
use crate::locale::run::APPROVAL_REJECTED;
use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::approval::gate::await_approval;
use crate::tools::approval::result::Approval;
use crate::tools::context::ToolContext;
use crate::tools::tool::Tool;

/// 명령 실행 확인 요청 동작 단위. 명령 문자열과 작업 디렉터리를 그대로 밝힘.
pub fn command_action(command: &str, working_dir: &str) -> ApprovalAction {
    ApprovalAction {
        description: APPROVAL_ACTION_COMMAND.to_owned(),
        command: command.to_owned(),
        working_dir: working_dir.to_owned(),
    }
}

/// 쓰기·실행 도구의 승인 결과. 쓰기 외는 승인으로 돌려줌.
/// 승인 표식이 있으면 소비하고 승인자를 거치지 않음(호출 단위).
/// 비동기 승인자가 없으면 기다리지 않고 즉시 `Missing`(승인자 미주입·비대화형 거부).
/// 비동기 승인자가 있으면 승인 응답·승인 기한·취소를 함께 듣는 비동기 게이트를 탐.
pub(crate) async fn approval_of(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> Approval {
    if !tool.executes_writes() {
        return Approval::Approved;
    }
    if context.take_approval_mark() {
        return Approval::Approved;
    }
    let Some(async_approver) = context.async_approver else {
        return Approval::Missing;
    };
    let action = approval_action(tool, arguments, context);
    let deadline = Duration::from_secs(context.config.agent.approval_deadline);
    await_approval(
        Some(async_approver),
        action,
        deadline,
        context.cancel.clone(),
    )
    .await
}

/// 거부 결과의 사유 문구. locale 키로 만료·미주입·취소를 밝힘.
pub(crate) fn reason_of(approval: Approval) -> &'static str {
    match approval {
        Approval::Expired => APPROVAL_EXPIRED,
        Approval::Missing => APPROVAL_MISSING,
        Approval::Cancelled => APPROVAL_CANCELLED,
        Approval::Rejected | Approval::Approved => APPROVAL_REJECTED,
    }
}

/// 확인 요청 동작 단위. 명령 문자열과 작업 디렉터리를 그대로 밝힘.
fn approval_action(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> ApprovalAction {
    let (command, working_dir) = command_fields(tool, arguments, context);
    command_action(&command, &working_dir)
}

/// 명령 문자열·작업 디렉터리. 인자가 없으면 도구 설명과 컨텍스트 작업 폴더를 밝힘.
fn command_fields(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> (String, String) {
    let command = arguments
        .get(COMMAND_KEY)
        .and_then(Value::as_str)
        .unwrap_or_else(|| tool.description())
        .to_owned();
    let working_dir = arguments
        .get(WORKING_DIR_KEY)
        .and_then(Value::as_str)
        .filter(|raw| !raw.is_empty())
        .map(|raw| context.working_dir.join(raw).display().to_string())
        .unwrap_or_else(|| context.working_dir.display().to_string());
    (command, working_dir)
}
