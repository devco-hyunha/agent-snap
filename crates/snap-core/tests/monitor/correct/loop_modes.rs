//! 교정 동작 모드 3종 동작 확인. 감지만은 자동 교정 안 함, 자동은 전략 적용, 상한 초과는 중단.

use snap_core::monitor::CorrectionError;
use snap_core::monitor::CorrectionLoop;
use snap_core::monitor::CorrectionMode;
use snap_core::monitor::Detection;

use crate::materials::drift_hit;

/// 감지 없음 결과. 시험 재료.
fn no_detection() -> Detection {
    Detection::None
}

/// 감지 있음 결과. 시험 재료.
fn found_hit() -> Detection {
    Detection::Found(Box::new(drift_hit()))
}

/// 기본 모드가 "감지만"인지 확인.
#[test]
fn default_mode_is_detect_only() {
    assert_eq!(
        CorrectionMode::default(),
        CorrectionMode::DetectOnly,
        "기본 모드는 감지만"
    );
}

/// 감지만 모드에서는 전략을 적용하지 않고 감지만 돌려주는지 확인.
#[test]
fn detect_only_does_not_apply_strategies() {
    let loop_ = CorrectionLoop::new(CorrectionMode::DetectOnly);
    let detection = found_hit();

    let applied = std::cell::Cell::new(0usize);
    let result = loop_.run(&detection, |_| {
        applied.set(applied.get() + 1);
        true
    });

    assert!(result.is_ok(), "감지만은 오류 없이 끝남");
    assert_eq!(applied.get(), 0, "감지만 모드에서는 전략 적용 호출이 없음");
}

/// 완전 끄기 모드에서도 감지만 돌려주고 전략은 적용하지 않는지 확인.
/// (감시 자체가 돌지 않는 것은 배선 단계 결정이라 여기서는 루프 동작만 확인.)
#[test]
fn off_mode_does_not_apply_strategies() {
    let loop_ = CorrectionLoop::new(CorrectionMode::Off);
    let detection = found_hit();

    let applied = std::cell::Cell::new(0usize);
    let result = loop_.run(&detection, |_| {
        applied.set(applied.get() + 1);
        true
    });

    assert!(result.is_ok(), "완전 끄기도 감지만 돌려줌");
    assert_eq!(applied.get(), 0, "완전 끄기 모드에서는 전략 적용이 없음");
}

/// 감지+교정 모드에서는 전략이 적용되고, 성공하면 감지를 그대로 돌려주는지 확인.
#[test]
fn detect_and_correct_applies_strategies_until_success() {
    let loop_ = CorrectionLoop::with_limit(CorrectionMode::DetectAndCorrect, 3);
    let detection = found_hit();

    let attempts = std::cell::RefCell::new(Vec::new());
    let result = loop_.run(&detection, |task| {
        attempts.borrow_mut().push(task.attempt);
        // 세 번째 시도에 성공하는 전략.
        task.attempt == 3
    });

    assert!(result.is_ok(), "상한 안에서 성공하면 오류 없음");
    assert_eq!(
        attempts.borrow().as_slice(),
        &[1, 2, 3],
        "시도는 1부터 상한까지 순서대로"
    );
}

/// 자동 교정 모드에서 전략이 상한을 넘으면 상한 초과 오류로 중단하는지 확인(2026-12-16 결정).
#[test]
fn exceeding_the_limit_stops_with_error() {
    let loop_ = CorrectionLoop::with_limit(CorrectionMode::DetectAndCorrect, 2);
    let detection = found_hit();

    let applied = std::cell::Cell::new(0usize);
    let result = loop_.run(&detection, |_| {
        applied.set(applied.get() + 1);
        // 전략이 끝내 실패하는 경우.
        false
    });

    assert_eq!(
        result,
        Err(CorrectionError::LimitExceeded),
        "상한 초과면 상한 초과 오류"
    );
    assert_eq!(applied.get(), 2, "상한만큼만 전략을 시도함");
}

/// 감지 없으면 어떤 모드에서도 전략을 적용하지 않는지 확인.
#[test]
fn no_detection_never_applies_strategies() {
    let loop_ = CorrectionLoop::new(CorrectionMode::DetectAndCorrect);
    let detection = no_detection();

    let applied = std::cell::Cell::new(0usize);
    let result = loop_.run(&detection, |_| {
        applied.set(applied.get() + 1);
        true
    });

    assert!(result.is_ok(), "감지 없으면 성공");
    assert_eq!(applied.get(), 0, "감지 없으면 전략 적용이 없음");
}
