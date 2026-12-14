//! 요약 압축 반복 제어 시험. 고정 상한 3회와 초과 뒤 백오프 확인(결정 71).

use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::consts::compact::COMPACT_MAX_ATTEMPTS;

#[test]
fn attempts_under_the_limit_are_allowed() {
    let mut state = AttemptState::new();

    assert!(state.allowed(), "fresh state may summarize");
    state.record_attempt(10);

    assert!(state.allowed(), "first attempt stays under the limit");
    state.record_attempt(10);
    state.record_attempt(10);

    assert_eq!(
        state.attempts(),
        COMPACT_MAX_ATTEMPTS,
        "three attempts recorded"
    );
    assert!(!state.allowed(), "limit reached");
}

#[test]
fn over_limit_requires_backoff_growth() {
    let mut state = AttemptState::new();
    for _ in 0..COMPACT_MAX_ATTEMPTS {
        state.record_attempt(10);
    }

    assert!(
        !state.backoff_passed(20),
        "twice the size is not enough growth"
    );
    assert!(
        state.backoff_passed(40),
        "four times the size passes the backoff"
    );
}

#[test]
fn may_retry_covers_allowed_and_backoff_paths() {
    let mut state = AttemptState::new();

    assert!(state.may_retry(5), "fresh state may retry");
    for _ in 0..COMPACT_MAX_ATTEMPTS {
        state.record_attempt(10);
    }

    assert!(!state.may_retry(11), "no growth means no retry");
    assert!(state.may_retry(40), "grown conversation allows retry");
}
