//! 등록 조회·인자 해석·계획 모드 판정·승인 확인 뒤 도구 호출 결과를 문자열로 변환.
//! 계획 모드는 승인보다 먼저 봄. 승인은 호출 단위 소비. 훅 지점은 `tool::hooks`가 맡음.

use crate::agent::arguments::parse_tool_arguments;
use crate::agent::tool::hooks::post_hook_body;
use crate::agent::tool::hooks::pre_hook_body;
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

/// 도구 호출 하나를 실행하고 모델에 돌려줄 본문으로 변환.
/// 미등록·복구 실패·계획 모드 거부·승인 거부는 짧은 오류 한 줄. 확인 거부는 질문 문구를 함께 밝힘.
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
    if let Err(reason) = crate::tools::validate_tool_arguments(tool, &arguments) {
        return format!("{ARGUMENTS_PARSE_FAILED}: {} ({reason})", call.name);
    }
    if is_blocked(context.plan_mode(), tool.executes_writes()) {
        return format!("{PLAN_MODE_WRITE_REJECTED}: {}", call.name);
    }
    if tool.is_denied() {
        return format!("{TOOL_APPROVAL_REJECTED}: {}", call.name);
    }
    let outcome = approval_of(tool, &arguments, context).await;
    if !outcome.approval.is_allowed() {
        return confirmation_body(outcome, &call.name);
    }
    if let Some(body) = pre_hook_body(&call.name, &arguments, context).await {
        return body;
    }
    if tool.records_checkpoint() {
        record_before_write(context, &format!("snap checkpoint: {}", call.name));
    }
    let result = tool.execute(context, &arguments).await.to_string();
    let post_lines = post_hook_body(&call.name, &arguments, context).await;
    context.clear_approval_mark();
    if post_lines.is_empty() {
        return result;
    }
    format!("{}\n{}", result, join_lines(&post_lines))
}

/// 승인 거부 결과를 모델에 돌려줄 본문. 확인(`Rejected`)이면 `ask_user` 질문과 사용자 거부 메모를 함께 밝힘.
fn confirmation_body(outcome: ApprovalOutcome, name: &str) -> String {
    let reason = reason_of(outcome.approval);
    if outcome.approval != Approval::Rejected {
        return format!("{TOOL_APPROVAL_REJECTED} ({reason}): {name}");
    }
    let note_line =
        crate::server::approval::session_allow::take_deny_note(&outcome.action.description)
            .map(|n| format!("\n{n}"))
            .unwrap_or_default();
    let arguments = ask_user_call_arguments(&outcome.action);
    format!(
        "{TOOL_APPROVAL_REJECTED} ({reason}): {name}{note_line}\n{}: {arguments}",
        ASK_USER_TOOL_NAME
    )
}

/// 후훅 관측 한 줄들을 이어 붙임. 거부·타임아웃 소실 경고가 결과에 함께 남는 창구.
fn join_lines(lines: &[String]) -> String {
    lines.join("\n")
}
