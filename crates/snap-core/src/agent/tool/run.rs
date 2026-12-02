//! 등록 조회·인자 해석·승인 확인 뒤 도구 호출 결과를 문자열로 만듦.
//!
//! 승인은 호출 단위 소비. 승인 표식을 받은 호출은 승인자를 거치지 않고 한 번만 실행되고,
//! 표식은 그 호출이 끝나면 사라짐. 승인 판별·조립은 `tools::approval`의 `call`이 맡음.

use crate::agent::arguments::parse_tool_arguments;
use crate::agent::types::RecordedToolCall;
use crate::locale::agent::ARGUMENTS_PARSE_FAILED;
use crate::locale::agent::TOOL_APPROVAL_REJECTED;
use crate::locale::agent::TOOL_NOT_REGISTERED;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;
use crate::tools::approval_of;
use crate::tools::reason_of;

/// 도구 호출 하나를 실행하고 모델에 돌려줄 본문으로 만듦.
/// 미등록·복구 실패·승인 거부는 짧은 오류 한 줄.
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
    let approval = approval_of(tool, &arguments, context).await;
    if !approval.is_allowed() {
        let reason = reason_of(approval);
        return format!("{TOOL_APPROVAL_REJECTED} ({reason}): {}", call.name);
    }
    let outcome = tool.execute(context, &arguments).to_string();
    context.clear_approval_mark();
    outcome
}
