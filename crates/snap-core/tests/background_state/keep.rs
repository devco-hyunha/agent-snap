//! 목록 보존·되살림 시험. 등록 항목이 지워지지 않음과 상태 표시 갱신을 확인.

use snap_core::tools::background::BackgroundEntry;
use snap_core::tools::background::BackgroundList;
use snap_core::tools::background::BackgroundState;
use snap_core::tools::background::TransitionReason;

#[test]
fn new_entry_starts_pending() {
    let entry = BackgroundEntry::new("echo a".to_owned(), TransitionReason::Explicit, 30, 0);

    assert_eq!(
        entry.state,
        BackgroundState::Pending,
        "new entry starts pending"
    );
    assert_eq!(entry.command, "echo a", "entry keeps the command string");
    assert_eq!(
        entry.reason,
        TransitionReason::Explicit,
        "entry keeps the transition reason"
    );
    assert_eq!(entry.check_at, 30, "entry keeps the check time");
    assert_eq!(
        entry.last_output_chars, 0,
        "new entry starts with an empty output baseline"
    );
}

#[test]
fn list_keeps_entries_without_removal() {
    let list = BackgroundList::new();

    list.register(BackgroundEntry::new(
        "first".to_owned(),
        TransitionReason::Explicit,
        30,
        0,
    ));
    list.register(BackgroundEntry::new(
        "second".to_owned(),
        TransitionReason::DeadlinePredicted,
        60,
        0,
    ));

    assert_eq!(list.len(), 2, "both entries stay registered");
    let snapshot = list.snapshot();
    assert_eq!(snapshot.len(), 2, "snapshot keeps both entries");
    assert_eq!(
        snapshot[0].command, "first",
        "snapshot follows registration order"
    );
    assert_eq!(
        snapshot[1].command, "second",
        "snapshot follows registration order"
    );
}

#[test]
fn set_state_revives_entry_to_running() {
    let list = BackgroundList::new();
    list.register(BackgroundEntry::new(
        "keep".to_owned(),
        TransitionReason::Explicit,
        30,
        0,
    ));

    list.set_state(0, BackgroundState::Running, TransitionReason::Rechecked);

    let snapshot = list.snapshot();
    assert_eq!(
        snapshot[0].state,
        BackgroundState::Running,
        "recheck revives the entry to running"
    );
    assert_eq!(
        snapshot[0].reason,
        TransitionReason::Rechecked,
        "revival reason is recorded"
    );
    assert_eq!(list.len(), 1, "revival keeps the entry, never removes it");
}

#[test]
fn set_state_marks_entry_ended_unknown() {
    let list = BackgroundList::new();
    list.register(BackgroundEntry::new(
        "gone".to_owned(),
        TransitionReason::Explicit,
        30,
        0,
    ));

    list.set_state(
        0,
        BackgroundState::EndedUnknown,
        TransitionReason::Rechecked,
    );

    let snapshot = list.snapshot();
    assert_eq!(
        snapshot[0].state,
        BackgroundState::EndedUnknown,
        "recheck marks the entry ended without a code"
    );
    assert_eq!(list.len(), 1, "ended entry stays in the list");
}

#[test]
fn set_state_on_missing_index_is_ignored() {
    let list = BackgroundList::new();
    list.register(BackgroundEntry::new(
        "one".to_owned(),
        TransitionReason::Explicit,
        30,
        0,
    ));

    list.set_state(9, BackgroundState::Running, TransitionReason::Rechecked);

    let snapshot = list.snapshot();
    assert_eq!(
        snapshot[0].state,
        BackgroundState::Pending,
        "missing index changes nothing"
    );
}
