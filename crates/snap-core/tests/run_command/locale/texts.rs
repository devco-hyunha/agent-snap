//! 빈 문구 검사 시험. 승인·실행·스키마 문구가 비어 있지 않음 확인함.

use snap_core::locale::run::APPROVAL_CANCELLED;
use snap_core::locale::run::APPROVAL_EXPIRED;
use snap_core::locale::run::APPROVAL_MISSING;
use snap_core::locale::run::RUN_COMMAND_EXPIRED;
use snap_core::locale::run::RUN_COMMAND_FAILED;
use snap_core::locale::run::RUN_COMMAND_SCHEMA_COMMAND;
use snap_core::locale::run::RUN_COMMAND_STATUS_MARK;

#[test]
fn approval_outcome_texts_are_not_empty() {
    assert!(!APPROVAL_EXPIRED.is_empty(), "expired text exists");
    assert!(!APPROVAL_MISSING.is_empty(), "missing text exists");
    assert!(!APPROVAL_CANCELLED.is_empty(), "cancelled text exists");
}

#[test]
fn run_command_texts_are_not_empty() {
    assert!(!RUN_COMMAND_EXPIRED.is_empty(), "run expired text exists");
    assert!(!RUN_COMMAND_FAILED.is_empty(), "run failed text exists");
    assert!(!RUN_COMMAND_STATUS_MARK.is_empty(), "status mark exists");
    assert!(
        !RUN_COMMAND_SCHEMA_COMMAND.is_empty(),
        "schema command text exists"
    );
}
