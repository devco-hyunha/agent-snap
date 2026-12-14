//! 실패 보고 요구: 압축 실패가 이유 종류로 보고되는지.
//! 재주입 시점·가리기는 `reinject`, 교체 맥락은 `replace` 파일이 맡음.

use snap_core::agent::MessageRecord;
use snap_core::agent::chat::CompactConnectFailure;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact_connect::run_compact;
use snap_core::session::RecordRedactor;

use super::materials::{BIG_WINDOW, good_summary};

#[test]
fn compact_failure_reasons_are_reported_as_kinds() {
    // 실패는 이유 종류로 보고됨(문구는 로케일이 정본). 대화가 없으면 NothingToDo.
    let mut record = MessageRecord::new();
    record.append_system_notice("규범만 있는 대화");
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();

    let result = run_compact(
        &mut record,
        BIG_WINDOW,
        &mut state,
        &mut registry,
        &redactor,
        None,
        &|_| good_summary(),
    );

    assert_eq!(
        result,
        Err(CompactConnectFailure::NothingToDo),
        "system-only conversation has nothing to compact"
    );
}
