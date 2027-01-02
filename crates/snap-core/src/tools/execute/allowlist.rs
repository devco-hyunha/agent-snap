//! `execute` 스크립트 도구 허용 목록. 허용 도구 판별과 허용 밖 거부 한곳 정본.
//!
//! 읽기 4종은 바로 허용하고 쓰기·명령 5종은 승인 게이트를 거쳐 실행.
//! 허용 목록을 넓혀도 쓰기 판정 도구는 승인 게이트를 먼저 지난 뒤 실행됨.

use crate::locale::execute::EXECUTE_TOOL_DENIED;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::ToolRegistry;
use crate::tools::execute::bridge;
use crate::tools::execute::engine::ToolCall;
use crate::tools::failure;

/// 스크립트에서 호출 가능한 도구 이름 목록(읽기 4종 + 승인 게이트 경유 쓰기·명령 5종).
pub const ALLOWED_TOOL_NAMES: [&str; 9] = [
    "read_file",
    "grep",
    "glob",
    "list_dir",
    "write_file",
    "edit_file",
    "delete_file",
    "move_file",
    "run_command",
];

/// 스크립트에서 도구 함수를 부를 때 쓰는 전역 함수 이름.
pub const TOOL_CALL_FUNCTION_NAME: &str = "call";

/// 허용 목록 안 이름인지 확인.
pub fn is_allowed(name: &str) -> bool {
    ALLOWED_TOOL_NAMES.contains(&name)
}

/// 스크립트 도구 함수가 부르는 본문. 허용 목록 확인 뒤 쓰기 판정 도구는 승인 게이트를 탐.
///
/// 허용 목록 밖 이름은 등록 여부와 무관하게 짧은 거부 사유를 냄.
/// `Tool::execute`가 비동기라 스크립트 워커(런타임 없음)에서는 실행만 새 스레드 런타임으로 돌림.
/// 승인 판정과 대기는 비동기 경로(`approval_of`)가 워커 런타임 안에서 맡음.
pub fn call_tool(
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    call: ToolCall,
) -> ToolOutcome {
    if !is_allowed(&call.name) {
        return failure(EXECUTE_TOOL_DENIED.to_owned());
    }
    let Some(tool) = registry.find(&call.name) else {
        return failure(EXECUTE_TOOL_DENIED.to_owned());
    };
    if tool.executes_writes() {
        return bridge::approved_call(registry, context, &call);
    }
    bridge::run_tool(tool, context, &call)
}
