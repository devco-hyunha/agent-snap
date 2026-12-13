//! 실패 보존 시험. 읽기 실패 시 마지막 정상본이 보존되는지(AC 3) 확인한다.
//! 읽기 실패를 삭제로 취급하지 않는 것이 이 시험의 대상이다.

use snap_core::agent::instruction_index::preserve::LastGood;
use snap_core::agent::instruction_index::preserve::keep_last_good;
use snap_core::agent::memory::body::BodyRead;

#[test]
fn successful_read_replaces_the_last_good_copy() {
    let last_good = LastGood::empty();

    let (kept, read) = keep_last_good(
        &last_good,
        &BodyRead::Present {
            text: "새 지시".to_owned(),
        },
        100,
    );

    assert_eq!(kept.text, "새 지시", "a success replaces the copy");
    assert_eq!(kept.seconds, 100, "the success time is recorded");
    assert!(
        matches!(read, BodyRead::Present { .. }),
        "read passes through"
    );
}

#[test]
fn failed_read_keeps_the_last_good_copy() {
    let last_good = LastGood {
        text: "마지막 정상본".to_owned(),
        seconds: 50,
    };

    let (kept, read) = keep_last_good(&last_good, &BodyRead::Failed, 100);

    assert_eq!(
        kept.text, "마지막 정상본",
        "a failed read does not erase the last good copy"
    );
    assert_eq!(kept.seconds, 50, "the old success time is kept");
    assert_eq!(read, BodyRead::Failed, "the failure is still reported");
}

#[test]
fn missing_read_keeps_the_last_good_copy_too() {
    let last_good = LastGood {
        text: "지난 지시".to_owned(),
        seconds: 40,
    };

    let (kept, _) = keep_last_good(&last_good, &BodyRead::Missing, 100);

    assert_eq!(
        kept.text, "지난 지시",
        "a missing file does not erase the last good copy"
    );
}

#[test]
fn first_read_failure_leaves_no_copy_and_reports_failure() {
    let last_good = LastGood::empty();

    let (kept, read) = keep_last_good(&last_good, &BodyRead::Failed, 100);

    assert!(!kept.has_text(), "no copy existed to keep");
    assert_eq!(read, BodyRead::Failed, "the failure is reported apart");
}
