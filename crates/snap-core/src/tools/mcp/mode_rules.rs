//! 서버 승인 모드와 도구 쓰기 판정의 결합.
//! 판정: 읽기 도구는 자동 통과, 쓰기 도구와 `ask_all` 모드 도구는 승인 대상(규칙 테이블 판정은 `judge`가 맡음).

use crate::consts::mcp::MCP_TOOL_ACTION;
use crate::consts::mcp::MCP_TOOL_WILDCARD_SUFFIX;
use crate::tools::RuleRow;
use crate::tools::RuleVerdict;
use crate::tools::approval::judge;
use crate::tools::approval::starts_with;
use crate::tools::mcp::approval_mode::ServerApprovalMode;
use crate::tools::mcp::approval_mode::approval_target;

/// 모드와 규칙 목록이 정한 이 도구의 최종 판정.
/// `judge`(거부→물어봄→허용 첫 매칭) 결과를 모드·쓰기 힌트와 결합함.
#[must_use]
pub fn tool_verdict(
    mode: ServerApprovalMode,
    tool_name: &str,
    server_name: &str,
    tool_writes: bool,
    rules: &[RuleRow],
) -> RuleVerdict {
    match judge(
        rules,
        |row, action, target| matches_tool(row, action, target, server_name),
        MCP_TOOL_ACTION,
        tool_name,
    )
    .verdict
    {
        RuleVerdict::Ask => {
            if approval_target(mode, tool_writes) {
                RuleVerdict::Ask
            } else {
                RuleVerdict::Allow
            }
        }
        RuleVerdict::Allow => RuleVerdict::Allow,
        RuleVerdict::Deny => RuleVerdict::Deny,
    }
}

/// 모드와 규칙 목록이 정한 이 도구의 승인 여부.
/// 허락(`Allow`)만 자동 통과하고, 물어봄(`Ask`)·거부(`Deny`)는 무승인 자동 실행을 막음.
#[must_use]
pub fn approval_required(
    mode: ServerApprovalMode,
    tool_name: &str,
    server_name: &str,
    tool_writes: bool,
    rules: &[RuleRow],
) -> bool {
    match tool_verdict(mode, tool_name, server_name, tool_writes, rules) {
        RuleVerdict::Allow => false,
        RuleVerdict::Ask | RuleVerdict::Deny => true,
    }
}

/// 규칙 행이 이 도구에 걸리는지 확인.
/// 와일드카드(`서버이름_*`)는 도구 이름 접두 매칭, 그 외는 도구 이름 완전 일치.
fn matches_tool(row: &RuleRow, action: &str, tool_name: &str, server_name: &str) -> bool {
    if row.action != MCP_TOOL_ACTION || action != MCP_TOOL_ACTION {
        return false;
    }
    if wildcard_row(row, server_name) {
        let prefix = wildcard_prefix(server_name);
        starts_with(&prefix, tool_name)
    } else {
        row.resource == tool_name
    }
}

/// 와일드카드(`서버이름_*`) 행인지 확인. `서버이름_` 접두 + 접미 `*`인지 봄.
fn wildcard_row(row: &RuleRow, server_name: &str) -> bool {
    let prefix = wildcard_prefix(server_name);
    starts_with(&prefix, &row.resource) && row.resource.ends_with(MCP_TOOL_WILDCARD_SUFFIX)
}

/// 와일드카드 접두 문자열(`서버이름_`). 도구 이름 접두 매칭에 씀(접미 `*`는 행 판정에서 따로 봄).
fn wildcard_prefix(server_name: &str) -> String {
    format!("{server_name}_")
}
