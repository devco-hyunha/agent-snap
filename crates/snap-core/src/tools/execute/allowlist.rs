//! `execute` 스크립트 허용 목록. 1차 허용 도구 이름과 허용 밖 거부 한곳 정본.
//!
//! 1차는 읽기 전용 4종만 스크립트에 노출하고 쓰기·편집·명령 도구는 허용 목록에 두지 않아 봉인함.
//! 허용 목록을 넓혀도 쓰기 판정 도구는 승인 게이트를 먼저 지난 뒤 실행됨.

use crate::locale::execute::EXECUTE_TOOL_DENIED;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::ToolRegistry;
use crate::tools::execute::bridge;
use crate::tools::execute::engine::ToolCall;
use crate::tools::failure;

/// 1차 허용 도구 이름. 스크립트 함수로 노출하는 4종만 담음.
pub const ALLOWED_TOOL_NAMES: [&str; 4] = ["read_file", "grep", "glob", "list_dir"];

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
