//! 점검 시각 계산 시험. 등록 시각 + 주기로 다음 점검 시각을 계산하고,
//! 시계 창구로 점검 시각 도달 전·후를 확인.

use snap_core::tools::background::BackgroundList;
use snap_core::tools::background::clock::Clock;
use snap_core::tools::background::clock::SystemClock;
use snap_core::tools::background::state::BackgroundEntry;
use snap_core::tools::background::state::TransitionReason;
use snap_core::tools::background::tick::is_due;
use snap_core::tools::background::tick::next_check_seconds;

/// 등록 시점의 다음 점검 시각은 등록 시각 + 주기 하나.
#[test]
fn next_check_adds_interval_to_registered_at() {
    assert_eq!(
        next_check_seconds(100, 30),
        130,
        "next check is registered time plus interval"
    );
    assert_eq!(
        next_check_seconds(u64::MAX, 30),
        u64::MAX,
        "saturating add keeps the maximum value"
    );
}

/// 점검 시각 도달 판별: 전에는 아니고, 점검 시각 이상이면 참.
#[test]
fn is_due_flips_at_the_check_time() {
    assert!(!is_due(130, 129), "before the check time is not due");
    assert!(is_due(130, 130), "exactly at the check time is due");
    assert!(is_due(130, 160), "after the check time is still due");
}

/// 목록 도달 인덱스는 항목마다 점검 시각(`check_at`)으로 계산.
#[test]
fn due_indexes_use_each_entry_check_time() {
    let list = BackgroundList::new();
    list.register(BackgroundEntry::new(
        "done-first".to_owned(),
        TransitionReason::Explicit,
        30,
        0,
    ));
    list.register(BackgroundEntry::new(
        "not-yet".to_owned(),
        TransitionReason::Explicit,
        130,
        0,
    ));

    let due = list.due_indexes(120);

    assert_eq!(due.len(), 1, "only the due entry is listed");
    assert_eq!(due[0].0, 0, "the first entry is the due one");
    assert_eq!(due[0].1, 30, "the entry carries its check time");
}

/// 점검 시각이 과거면 지금 시각에 이미 도달로 잡힘.
#[test]
fn past_check_time_is_due_at_now() {
    assert!(is_due(100, 130), "a check time older than now is due");
}

/// 시계 트레이트는 주입 재료로 씀. 값은 트레이트 창구를 통해 읽음.
#[test]
fn clock_trait_carries_the_time_value() {
    let clock = SystemClock;
    let now = Clock::now_seconds(&clock);

    assert!(now > 0, "system clock reads a positive second value");
}
