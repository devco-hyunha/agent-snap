//! 검증 명령 성공·실패 경로 시험. 종료 코드와 출력 본문을 확인.

use std::path::Path;
use std::time::Duration;

use snap_core::locale::run::RUN_VERIFY_FAILED;
use snap_core::locale::run::RUN_VERIFY_SUCCESS;
use snap_core::run::run_verify;
use snap_core::tools::RuleRow;

use crate::verify::commands::FAILURE_COMMAND;
use crate::verify::commands::SUCCESS_COMMAND;

/// 시험용 규칙 테이블. 검증 명령 실행을 허락하는 행 하나.
/// 규칙 `action` 열은 동작 단위 영문 고정 키(`command-run`)와 매칭됨.
fn allow_rule() -> Vec<RuleRow> {
    vec![RuleRow {
        action: "command-run".to_owned(),
        resource: String::new(),
        effect: "allow".to_owned(),
    }]
}

/// 검증 명령 성공 경로: 종료 코드 0이면 성공 표시와 출력이 함께 오는지 확인.
#[test]
fn zero_exit_code_marks_success() {
    let deadline = Duration::from_secs(10);

    let outcome = run_verify(SUCCESS_COMMAND, Path::new("."), &allow_rule(), deadline);

    assert!(outcome.success, "exit code 0 is a success: {outcome:?}");
    assert!(
        outcome.output.contains(RUN_VERIFY_SUCCESS.as_str()),
        "success output carries the mark: {outcome:?}"
    );
    assert!(
        outcome.output.contains("verify-ok"),
        "command output reaches the result: {outcome:?}"
    );
}

/// 검증 명령 실패 경로: 종료 코드가 0이 아니면 실패 표시로 끝내는지 확인.
#[test]
fn nonzero_exit_code_marks_failure() {
    let deadline = Duration::from_secs(10);

    let outcome = run_verify(FAILURE_COMMAND, Path::new("."), &allow_rule(), deadline);

    assert!(
        !outcome.success,
        "nonzero exit code is a failure: {outcome:?}"
    );
    assert!(
        outcome.output.contains(RUN_VERIFY_FAILED.as_str()),
        "failure output carries the mark: {outcome:?}"
    );
}
