//! 검증 명령 경로와 단발 실행 경로가 같은 규칙 행으로 통과하는지 확인하는 시험.
//! 두 경로가 같은 매칭 축(동작 단위 영문 고정 키 + 도구 이름)을 쓰는지를 확인.

use std::path::Path;
use std::time::Duration;

use snap_core::consts::rules::RULE_ACTION_COMMAND;
use snap_core::locale::run::RUN_VERIFY_REJECTED;
use snap_core::locale::run::RUN_VERIFY_SUCCESS;
use snap_core::run::RejectAll;
use snap_core::run::run_verify;
use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::AsyncApprover;
use snap_core::tools::RuleRow;

use crate::verify::commands::SUCCESS_COMMAND;

/// 두 경로가 함께 쓰는 규칙 행 한 개. 동작 단위 영문 고정 키 + 빈 도구 패턴(모두 걸림).
fn shared_rule() -> Vec<RuleRow> {
    vec![RuleRow {
        action: RULE_ACTION_COMMAND.to_owned(),
        resource: String::new(),
        effect: "allow".to_owned(),
    }]
}

/// 검증 명령 경로(`run_verify`)가 같은 규칙 행으로 통과하는지 확인.
#[test]
fn verify_path_passes_shared_rule() {
    let outcome = run_verify(
        SUCCESS_COMMAND,
        Path::new("."),
        &shared_rule(),
        Duration::from_secs(10),
    );

    assert!(
        outcome.success && outcome.output.contains(RUN_VERIFY_SUCCESS.as_str()),
        "verify path passes the shared rule: {outcome:?}"
    );
}

/// 단발 실행 경로(`AsyncRuleApprover`)가 같은 규칙 행으로 통과하는지 확인.
#[tokio::test]
async fn run_once_path_passes_shared_rule() {
    let action = ApprovalAction {
        description: "명령 실행".to_owned(),
        action_key: RULE_ACTION_COMMAND.to_owned(),
        tool_name: "run_command".to_owned(),
        command: "echo run-ok".to_owned(),
        working_dir: ".".to_owned(),
    };
    let rules = shared_rule();
    let approver = snap_core::run::AsyncRuleApprover::new(&rules, &RejectAll);

    let result = approver.request(action).await;

    assert_eq!(
        result,
        Approval::Approved,
        "run_once path passes the shared rule"
    );
}

/// 로케일 문구만 쓴 규칙 행은 두 경로 모두 통과시키지 못함(영문 고정 키 행이 있을 때만 통과).
#[tokio::test]
async fn locale_only_rule_passes_neither_path() {
    let locale_rule = vec![RuleRow {
        action: "명령 실행".to_owned(),
        resource: String::new(),
        effect: "allow".to_owned(),
    }];

    // 검증 명령 경로: 로케일 문구 행은 걸리지 않아 거부.
    let outcome = run_verify(
        SUCCESS_COMMAND,
        Path::new("."),
        &locale_rule,
        Duration::from_secs(10),
    );
    assert!(
        !outcome.success && outcome.output.contains(RUN_VERIFY_REJECTED.as_str()),
        "locale-only rule does not pass the verify path: {outcome:?}"
    );

    // 단발 실행 경로: 로케일 문구 행은 걸리지 않아 거부.
    let action = ApprovalAction {
        description: "명령 실행".to_owned(),
        action_key: RULE_ACTION_COMMAND.to_owned(),
        tool_name: "run_command".to_owned(),
        command: "echo run-ok".to_owned(),
        working_dir: ".".to_owned(),
    };
    let approver = snap_core::run::AsyncRuleApprover::new(&locale_rule, &RejectAll);
    let result = approver.request(action).await;
    assert_eq!(
        result,
        Approval::Rejected,
        "locale-only rule does not pass the run_once path"
    );
}
