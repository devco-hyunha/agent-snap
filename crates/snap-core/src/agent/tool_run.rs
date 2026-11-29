//! 도구 호출 실행 자리. 등록 목록 조회·인자 해석·승인 확인·결과 문자열 만들기를 한 책임으로 묶음.

use crate::agent::arguments::parse_tool_arguments;
use crate::agent::types::RecordedToolCall;
use crate::locale::agent::ARGUMENTS_PARSE_FAILED;
use crate::locale::agent::TOOL_APPROVAL_REJECTED;
use crate::locale::agent::TOOL_NOT_REGISTERED;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;

/// 도구 호출 하나를 실행하고 모델에 돌려줄 본문 문자열로 만듦.
///
/// 등록되지 않은 이름·복구 실패·승인 거부는 짧은 오류 한 줄로 돌려준다.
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

/// 쓰기·실행 도구의 승인 여부. 쓰기 외 도구는 확인 없이 통과.
///
/// `approve`의 두 번째 인자는 사람이 읽는 동작 단위 설명이라, 도구 트레이트의 `description`을 넘긴다.
/// 03-6 기본 구현에서 화면 문구를 만드는 자리다.
fn is_approved(tool: &dyn Tool, call: &RecordedToolCall, context: &ToolContext<'_>) -> bool {
    !tool.executes_writes()
        || context
            .approver
            .approve(&call.name, tool.description())
            .is_allowed()
}
