//! 나이 표기와 색인 상한 시험. 수정 시각 기반 나이 표시, 상한 판정 확인(결정 73).

use snap_core::agent::memory::age::age_mark;
use snap_core::agent::memory::age::indexed_line_with_age;
use snap_core::agent::memory::limits::IndexLimit;
use snap_core::agent::memory::limits::apply_limit;
use snap_core::consts::memory::MEMORY_INDEX_MAX_BYTES;

#[test]
fn elapsed_seconds_are_reported() {
    let mark = age_mark(1_000, 700);

    assert!(
        mark.contains("300"),
        "elapsed seconds appear in the age mark"
    );
}

#[test]
fn future_modification_clamps_to_zero() {
    let mark = age_mark(100, 200);

    assert!(
        mark.contains("0"),
        "a future modification reads as zero elapsed"
    );
}

#[test]
fn index_line_carries_the_age_suffix() {
    let line = indexed_line_with_age("- 푸시는 금지", 1_000, 940);

    assert!(
        line.starts_with("- 푸시는 금지"),
        "the original line text is kept verbatim"
    );
    assert!(
        line.contains("60"),
        "elapsed seconds appear in the age suffix"
    );
}

#[test]
fn within_limit_has_no_overflow() {
    assert_eq!(
        apply_limit(MEMORY_INDEX_MAX_BYTES),
        IndexLimit::WithinLimit,
        "exactly at the limit is within"
    );
    assert_eq!(
        apply_limit(MEMORY_INDEX_MAX_BYTES - 1),
        IndexLimit::WithinLimit,
        "below the limit is within"
    );
}

#[test]
fn over_limit_reports_the_overflow() {
    assert_eq!(
        apply_limit(MEMORY_INDEX_MAX_BYTES + 100),
        IndexLimit::OverLimit { over_by: 100 },
        "bytes past the limit are reported"
    );
}
