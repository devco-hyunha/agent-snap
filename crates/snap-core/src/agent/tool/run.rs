//! 등록 조회·인자 해석·승인 확인 뒤 도구 호출 결과를 문자열로 만듦.

use crate::agent::arguments::parse_tool_arguments;
use crate::agent::types::RecordedToolCall;
use crate::locale::agent::ARGUMENTS_PARSE_FAILED;
use crate::locale::agent::TOOL_APPROVAL_REJECTED;
use crate::locale::agent::TOOL_NOT_REGISTERED;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;

/// 도구 호출 하나를 실행하고 모델에 돌려줄 본문으로 만듦.
/// 미등록·복구 실패·승인 거부는 짧은 오류 한 줄.
pub fn run_call(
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
    if !is_approved(tool, call, context) {
        return format!("{TOOL_APPROVAL_REJECTED}: {}", call.name);
    }
    tool.execute(context, &arguments).to_string()
}

/// 쓰기·실행 도구의 승인 여부. 쓰기 외는 바로 통과.
/// `approve` 두 번째 인자는 도구 `description`.
fn is_approved(tool: &dyn Tool, call: &RecordedToolCall, context: &ToolContext<'_>) -> bool {
    !tool.executes_writes()
        || context
            .approver
            .approve(&call.name, tool.description())
            .is_allowed()
}
