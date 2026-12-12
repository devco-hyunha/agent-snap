//! 단발 실행 도구 등록·승인자 2종·플래그 교체 시험.
//! 규칙 테이블 통과/거부, `--auto-approve` 플래그 유무별 승인자 교체를 확인.
//! 규칙 `action` 열은 동작 단위 영문 고정 키, `resource` 열은 도구 이름과 매칭됨.

use snap_core::run::RejectAll;
use snap_core::tools::Approval;
use snap_core::tools::Approver;
use snap_core::tools::RuleApprover;
use snap_core::tools::RuleRow;

/// 시험용 동작 단위 영문 고정 키. 제품 경로는 `consts::rules`의 `RULE_ACTION_*`가 오지만,
/// 시험에서는 규칙 매칭 확인이 목적이므로 임의 키를 씀.
const TEST_ACTION: &str = "test-run";

/// 기본 승인자(규칙 테이블 + RejectAll): `allow` 규칙이 있으면 통과.
#[test]
fn rule_approver_with_allow_passes() {
    let rules = vec![RuleRow {
        action: TEST_ACTION.to_owned(),
        resource: String::new(),
        effect: "allow".to_owned(),
    }];
    let approver = RuleApprover::new(&rules, &RejectAll);
    let result = approver.approve("write_file", TEST_ACTION);
    assert_eq!(result, Approval::Approved, "allow rule lets it through");
}

/// 기본 승인자(규칙 테이블 + RejectAll): 규칙 없으면 `ask`로 떨어져 거부.
#[test]
fn rule_approver_without_rules_rejects() {
    let rules: Vec<RuleRow> = Vec::new();
    let approver = RuleApprover::new(&rules, &RejectAll);
    let result = approver.approve("write_file", TEST_ACTION);
    assert_eq!(
        result,
        Approval::Rejected,
        "no rules means ask means reject"
    );
}

/// 기본 승인자(규칙 테이블 + RejectAll): `deny` 규칙이 있으면 거부.
#[test]
fn rule_approver_with_deny_rejects() {
    let rules = vec![RuleRow {
        action: TEST_ACTION.to_owned(),
        resource: String::new(),
        effect: "deny".to_owned(),
    }];
    let approver = RuleApprover::new(&rules, &RejectAll);
    let result = approver.approve("write_file", TEST_ACTION);
    assert_eq!(result, Approval::Rejected, "deny rule blocks it");
}

/// `--auto-approve` 플래그 시에도 `deny` 규칙은 거부(규칙 테이블이 먼저).
#[test]
fn deny_rule_blocks_even_with_auto_approve() {
    let rules = vec![RuleRow {
        action: TEST_ACTION.to_owned(),
        resource: String::new(),
        effect: "deny".to_owned(),
    }];
    // 동기 경로: RuleApprover + 내부 승인자가 있어도 deny는 거부
    let inner = snap_core::tools::RuleApprover::new(&rules, &AlwaysApprove);
    let result = inner.approve("write_file", TEST_ACTION);
    assert_eq!(
        result,
        Approval::Rejected,
        "deny rule blocks even with approving inner"
    );
}

/// `RejectAll`은 항상 거부인지 확인.
#[test]
fn reject_always_rejects() {
    let result = RejectAll.approve("write_file", TEST_ACTION);
    assert_eq!(result, Approval::Rejected, "RejectAll always rejects");
}

/// 시험용: 항상 승인하는 내부 승인자.
struct AlwaysApprove;

impl Approver for AlwaysApprove {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Approved
    }
}
