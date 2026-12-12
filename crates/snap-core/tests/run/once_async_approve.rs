//! 비동기 승인자 책임용 시험. `AsyncRuleApprover`와 `AsyncApproveAll`의 `request`를 직접 확인.
//! 제품 경로(`run_once`)에서 실제로 쓰이는 비동기 승인자의 판정 로직을 검증.

use snap_core::run::RejectAll;
use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::AsyncApprover;
use snap_core::tools::RuleRow;

/// 시험용 동작 단위. 규칙 매칭은 `action_key`·`tool_name` 축을 쓰고, 화면 표시는 `description`이 맡음.
fn test_action() -> ApprovalAction {
    ApprovalAction {
        description: "테스트 동작".to_owned(),
        action_key: "test-run".to_owned(),
        tool_name: "test-tool".to_owned(),
        command: "test".to_owned(),
        working_dir: "/tmp".to_owned(),
    }
}

/// `AsyncRuleApprover`: `allow` 규칙이 있으면 통과.
#[tokio::test]
async fn async_rule_approver_with_allow_passes() {
    let rules = vec![RuleRow {
        action: "test-run".to_owned(),
        resource: String::new(),
        effect: "allow".to_owned(),
    }];
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &RejectAll);
    let result = approver.request(test_action()).await;
    assert_eq!(result, Approval::Approved, "allow rule lets it through");
}

/// `AsyncRuleApprover`: 규칙 없으면 `ask`로 떨어져 `RejectAll`이 거부.
#[tokio::test]
async fn async_rule_approver_without_rules_rejects() {
    let rules: Vec<RuleRow> = Vec::new();
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &RejectAll);
    let result = approver.request(test_action()).await;
    assert_eq!(
        result,
        Approval::Rejected,
        "no rules means ask means reject"
    );
}

/// `AsyncRuleApprover`: `deny` 규칙이 있으면 거부.
#[tokio::test]
async fn async_rule_approver_with_deny_rejects() {
    let rules = vec![RuleRow {
        action: "test-run".to_owned(),
        resource: String::new(),
        effect: "deny".to_owned(),
    }];
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &RejectAll);
    let result = approver.request(test_action()).await;
    assert_eq!(result, Approval::Rejected, "deny rule blocks it");
}

/// `AsyncApproveAll`: 항상 승인.
#[tokio::test]
async fn async_approve_all_always_approves() {
    let approver = snap_core::run::AsyncApproveAll;
    let result = approver.request(test_action()).await;
    assert_eq!(
        result,
        Approval::Approved,
        "AsyncApproveAll always approves"
    );
}

/// `AsyncRuleApprover` + `AsyncApproveAll` 내부: `deny`는 여전히 거부.
#[tokio::test]
async fn async_deny_blocks_even_with_approve_all_inner() {
    let rules = vec![RuleRow {
        action: "test-run".to_owned(),
        resource: String::new(),
        effect: "deny".to_owned(),
    }];
    let inner = snap_core::run::AsyncApproveAll;
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &inner);
    let result = approver.request(test_action()).await;
    assert_eq!(
        result,
        Approval::Rejected,
        "deny rule blocks even with approving inner"
    );
}

/// `AsyncRuleApprover`: `resource` 열은 도구 이름과 매칭됨(다른 도구의 행은 안 걸림).
#[tokio::test]
async fn async_rule_resource_matches_tool_name() {
    let rules = vec![RuleRow {
        action: "test-run".to_owned(),
        resource: "other-tool".to_owned(),
        effect: "allow".to_owned(),
    }];
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &RejectAll);
    let result = approver.request(test_action()).await;
    assert_eq!(
        result,
        Approval::Rejected,
        "rule for a different tool does not match this tool"
    );
}

/// `AsyncRuleApprover`: `resource` 열이 도구 이름 접두면 걸림(접두 매칭).
#[tokio::test]
async fn async_rule_resource_matches_tool_name_prefix() {
    let rules = vec![RuleRow {
        action: "test-run".to_owned(),
        resource: "test".to_owned(),
        effect: "allow".to_owned(),
    }];
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &RejectAll);
    let result = approver.request(test_action()).await;
    assert_eq!(
        result,
        Approval::Approved,
        "prefix of the tool name matches"
    );
}

/// `AsyncRuleApprover`: 로케일 문구(`description`)는 규칙 매칭에 쓰지 않음.
#[tokio::test]
async fn async_rule_ignores_locale_description() {
    // 규칙 `action` 열이 로케일 문구와 같은 값을 써도 매칭되지 않음(`action_key`와 비교).
    let rules = vec![RuleRow {
        action: "테스트 동작".to_owned(),
        resource: String::new(),
        effect: "allow".to_owned(),
    }];
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &RejectAll);
    let result = approver.request(test_action()).await;
    assert_eq!(
        result,
        Approval::Rejected,
        "locale description is not a matching key"
    );
}
