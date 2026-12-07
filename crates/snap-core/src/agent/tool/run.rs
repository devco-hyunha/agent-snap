//! 등록 조회·인자 해석·계획 모드 판정·승인 확인 뒤 도구 호출 결과를 문자열로 만듦.
//!
//! 계획 모드는 승인보다 먼저 본다. 모드에서 쓰기 도구는 승인자가 있어도 거부됨.
//! 승인은 호출 단위 소비. 승인 표식을 받은 호출은 승인자를 거치지 않고 한 번만 실행되고,
//! 표식은 그 호출이 끝나면 사라짐. 승인 판별·조립은 `tools::approval`의 `call`이 맡음.
//! 확인(`Rejected`) 결과는 `ask_user` 호출 조립(`tools::support::question`)로 이어 묻는다.
//! 승인 통과 뒤 쓰기 도구는 실행 전에 이전 상태를 체크포인트로 기록함(결정 31).

use crate::agent::arguments::parse_tool_arguments;
use crate::agent::types::RecordedToolCall;
use crate::consts::ask_user::ASK_USER_TOOL_NAME;
use crate::locale::agent::ARGUMENTS_PARSE_FAILED;
use crate::locale::agent::TOOL_APPROVAL_REJECTED;
use crate::locale::agent::TOOL_NOT_REGISTERED;
use crate::locale::plan_mode::PLAN_MODE_WRITE_REJECTED;
use crate::tools::Approval;
use crate::tools::ApprovalOutcome;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;
use crate::tools::approval_of;
use crate::tools::checkpoint::record_before_write;
use crate::tools::plan_mode::is_blocked;
use crate::tools::reason_of;
use crate::tools::support::question::ask_user_call_arguments;

/// 도구 호출 하나를 실행하고 모델에 돌려줄 본문으로 만듦.
/// 미등록·복구 실패·계획 모드 거부·승인 거부는 짧은 오류 한 줄.
/// 확인(`Rejected`) 거부는 질문 문구를 함께 밝히고 다음 턴에 이어서 묻는다.
pub async fn run_call(
    call: &RecordedToolCall,
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
) -> String {
    let Some(tool) = registry.find(&call.name) else {
        return format!("{TOOL_NOT_REGISTERED}: {}", call.name);
    };
    let Some(arguments) = parse_tool_arguments(&call.arguments) else {
        return format!("{ARGUMENTS_PARSE_FAILED}: {}", call.name);
    };
    if is_blocked(context.plan_mode(), tool.executes_writes()) {
        return format!("{PLAN_MODE_WRITE_REJECTED}: {}", call.name);
    }
    let outcome = approval_of(tool, &arguments, context).await;
    if !outcome.approval.is_allowed() {
        return confirmation_body(outcome, &call.name);
    }
    if tool.executes_writes() {
        record_before_write(context, &format!("snap checkpoint: {}", call.name));
    }
    let result = tool.execute(context, &arguments).to_string();
    context.clear_approval_mark();
    result
}

/// 승인 거부 결과를 모델에 돌려줄 본문. 확인(`Rejected`)이면 `ask_user` 질문을 함께 밝힘.
fn confirmation_body(outcome: ApprovalOutcome, name: &str) -> String {
    let reason = reason_of(outcome.approval);
    if outcome.approval != Approval::Rejected {
        return format!("{TOOL_APPROVAL_REJECTED} ({reason}): {name}");
    }
    let arguments = ask_user_call_arguments(&outcome.action);
    format!(
        "{TOOL_APPROVAL_REJECTED} ({reason}): {name}\n{}: {arguments}",
        ASK_USER_TOOL_NAME
    )
}
