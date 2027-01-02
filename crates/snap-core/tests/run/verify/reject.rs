//! 검증 명령 거부 경로 시험. 규칙 테이블이 허락하지 않으면 실행하지 않는지 확인.

use std::path::Path;
use std::time::Duration;

use snap_core::locale::run::RUN_VERIFY_REJECTED;
use snap_core::run::run_verify;
use snap_core::tools::RuleRow;

/// 거부 경로: 규칙 테이블에 거부 행이 있으면 실행하지 않는지 확인.
/// 규칙 `action` 열은 동작 단위 영문 고정 키(`command-run`)와 매칭됨.
#[test]
fn deny_rule_blocks_the_command() {
    let rules = vec![RuleRow {
        action: "command-run".to_owned(),
        resource: String::new(),
        effect: "deny".to_owned(),
    }];

    let outcome = run_verify("echo ran", Path::new("."), &rules, Duration::from_secs(10));

    assert!(!outcome.success, "deny rule blocks the command");
    assert!(
        outcome.output.contains(RUN_VERIFY_REJECTED.as_str()),
        "rejection uses the rejected locale key: {outcome:?}"
    );
}

/// 거부 경로: 규칙 테이블이 비어 있으면 확인(ask)으로 보아 거부하는지 확인.
#[test]
fn empty_rules_reject_without_interactive_window() {
    let outcome = run_verify("echo ran", Path::new("."), &[], Duration::from_secs(10));

    assert!(
        !outcome.success,
        "empty rules fall back to ask, which is rejected here"
    );
    assert!(
        outcome.output.contains(RUN_VERIFY_REJECTED.as_str()),
        "empty rules yield the rejected locale key: {outcome:?}"
    );
}
