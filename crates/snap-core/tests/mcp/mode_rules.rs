//! 모드×와일드카드 결합 판정 시험. 규칙 테이블(거부→물어봄→허용 첫 매칭)과
//! 와일드카드(`서버이름_*`) 걸림의 결합 확인. 규칙이 걸리지 않으면 모드×쓰기 힌트 판정만 남음.

use snap_core::consts::mcp::MCP_TOOL_ACTION;
use snap_core::tools::RuleRow;
use snap_core::tools::RuleVerdict;
use snap_core::tools::mcp::approval_mode::ServerApprovalMode;
use snap_core::tools::mcp::mode_rules::approval_required;
use snap_core::tools::mcp::mode_rules::tool_verdict;

/// 규칙 행 하나 만들기. 동작 단위는 MCP 도구 단위.
fn row(resource: &str, effect: &str) -> RuleRow {
    RuleRow {
        action: MCP_TOOL_ACTION.to_owned(),
        resource: resource.to_owned(),
        effect: effect.to_owned(),
    }
}

/// 와일드카드 규칙이 걸려도 확인(`ask`)이면 모드 판정 그대로.
#[test]
fn wildcard_ask_row_follows_mode_verdict() {
    let rules = vec![row("docs_*", "ask")];
    assert!(
        !approval_required(
            ServerApprovalMode::AllowList,
            "docs_read",
            "docs",
            false,
            &rules
        ),
        "읽기 도구 + 허용 목록은 확인 행이어도 자동 통과"
    );
    assert!(
        approval_required(
            ServerApprovalMode::AllowList,
            "docs_write",
            "docs",
            true,
            &rules
        ),
        "쓰기 도구 + 허용 목록은 확인 행이면 승인 대상"
    );
    assert!(
        approval_required(
            ServerApprovalMode::AskAll,
            "docs_read",
            "docs",
            false,
            &rules
        ),
        "읽기 도구 + 전부 물어봄은 확인 행이어도 승인 대상"
    );
}

/// 거부(`deny`) 행: 모드와 무관하게 무승인 자동 실행을 막고 `Deny` 판정을 돌려줌.
#[test]
fn deny_row_blocks_regardless_of_mode() {
    let rules = vec![row("docs_*", "deny")];
    assert_eq!(
        tool_verdict(
            ServerApprovalMode::AskAll,
            "docs_write",
            "docs",
            true,
            &rules
        ),
        RuleVerdict::Deny,
        "거부 행은 전부 물어봄 모드에서도 Deny 판정"
    );
    assert!(
        approval_required(
            ServerApprovalMode::AskAll,
            "docs_write",
            "docs",
            true,
            &rules
        ),
        "거부 행은 자동 통과하지 않음"
    );
    assert_eq!(
        tool_verdict(
            ServerApprovalMode::AllowList,
            "docs_read",
            "docs",
            false,
            &rules
        ),
        RuleVerdict::Deny,
        "거부 행은 읽기 도구에도 그대로 적용"
    );
    assert!(
        approval_required(
            ServerApprovalMode::AllowList,
            "docs_read",
            "docs",
            false,
            &rules
        ),
        "거부 행은 읽기 도구에서도 자동 통과하지 않음"
    );
}

/// 허락(`allow`) 행: 모드와 무관하게 승인을 생략함.
#[test]
fn allow_row_skips_approval() {
    let rules = vec![row("docs_*", "allow")];
    assert_eq!(
        tool_verdict(
            ServerApprovalMode::AskAll,
            "docs_write",
            "docs",
            true,
            &rules
        ),
        RuleVerdict::Allow,
        "허락 행은 전부 물어봄 모드에서도 Allow 판정"
    );
    assert!(
        !approval_required(
            ServerApprovalMode::AskAll,
            "docs_write",
            "docs",
            true,
            &rules
        ),
        "허락 행은 승인을 생략함"
    );
    assert!(
        !approval_required(
            ServerApprovalMode::AllowList,
            "docs_read",
            "docs",
            false,
            &rules
        ),
        "허락 행은 읽기 도구 + 허용 목록에서도 자동 통과"
    );
}

/// 와일드카드에 걸리지 않는 도구는 모드 판정 그대로.
#[test]
fn wildcard_rule_skips_other_tools() {
    let rules = vec![row("docs_*", "deny")];
    assert!(
        !approval_required(
            ServerApprovalMode::AllowList,
            "notes_read",
            "docs",
            false,
            &rules
        ),
        "다른 서버 접두 도구는 규칙에 걸리지 않음"
    );
    // "docsx_write"는 "docs_" 접두가 없어 와일드카드에 걸리지 않음.
    // 쓰기 도구는 모드에 따라 승인 대상이 되지만, 이 시험은 와일드카드 매칭만 확인.
    assert!(
        approval_required(
            ServerApprovalMode::AskWrites,
            "docsx_write",
            "docs",
            true,
            &rules
        ),
        "걸리지 않는 쓰기 도구는 모드 판정을 그대로 받음"
    );
}

/// 규칙이 없으면 모드×쓰기 힌트 판정만 남음. 어디에도 안 걸리면 확인(`ask`).
#[test]
fn without_rules_mode_decides() {
    let rules: Vec<RuleRow> = Vec::new();
    assert!(
        !approval_required(
            ServerApprovalMode::AllowList,
            "read_doc",
            "srv",
            false,
            &rules
        ),
        "읽기 도구는 자동 통과"
    );
    assert!(
        approval_required(
            ServerApprovalMode::AllowList,
            "write_doc",
            "srv",
            true,
            &rules
        ),
        "쓰기 도구는 승인 대상"
    );
    assert!(
        approval_required(ServerApprovalMode::AskAll, "read_doc", "srv", false, &rules),
        "전부 물어봄 모드는 읽기도 승인 대상"
    );
}

/// 도구 이름 완전 일치 행도 걸림. 거부 행이면 모드와 무관하게 막힘.
#[test]
fn exact_tool_name_row_matches() {
    let rules = vec![row("docs_write", "deny")];
    assert_eq!(
        tool_verdict(
            ServerApprovalMode::AskAll,
            "docs_write",
            "docs",
            true,
            &rules
        ),
        RuleVerdict::Deny,
        "도구 이름 완전 일치 거부 행은 Deny 판정"
    );
    assert!(
        approval_required(
            ServerApprovalMode::AskAll,
            "docs_write",
            "docs",
            true,
            &rules
        ),
        "도구 이름 완전 일치 거부 행은 자동 통과하지 않음"
    );
    assert_eq!(
        tool_verdict(
            ServerApprovalMode::AskAll,
            "other_tool",
            "docs",
            true,
            &rules
        ),
        RuleVerdict::Ask,
        "완전 일치하지 않는 도구는 모드 판정을 그대로 받음"
    );
}

/// 서버 이름 그대로인 행: 와일드카드·완전 일치 매칭 아님.
#[test]
fn exact_server_name_row_does_not_match_wrong_prefix() {
    let rules = vec![row("docs", "deny")];
    assert_eq!(
        tool_verdict(ServerApprovalMode::AllowList, "docs", "docs", false, &rules),
        RuleVerdict::Deny,
        "서버 이름과 도구 이름이 같은 행은 완전 일치로 걸림"
    );
    assert!(
        approval_required(ServerApprovalMode::AllowList, "docs", "docs", false, &rules),
        "완전 일치 거부 행은 자동 통과하지 않음"
    );
    assert!(
        approval_required(
            ServerApprovalMode::AskWrites,
            "docsx_write",
            "docs",
            true,
            &rules
        ),
        "서버 이름 그대로인 행은 다른 도구에 걸리지 않음"
    );
}
