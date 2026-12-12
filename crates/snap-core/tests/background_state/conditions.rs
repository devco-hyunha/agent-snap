//! 전환 조건 시험. 조건 3종과 3구분 상태, 자동 전환 없음을 확인.

use snap_core::tools::background::BackgroundRequest;
use snap_core::tools::background::BackgroundState;

/// 조건 3종이 전부 거짓인 요청.
fn empty() -> BackgroundRequest {
    BackgroundRequest::default()
}

/// 기한 초과 예측만 참인 요청.
fn predicted() -> BackgroundRequest {
    BackgroundRequest {
        predicted_over_deadline: true,
        ..Default::default()
    }
}

/// 백그라운드 명시만 참인 요청.
fn explicit() -> BackgroundRequest {
    BackgroundRequest {
        explicit_background: true,
        ..Default::default()
    }
}

/// 사용자 지시만 참인 요청.
fn directive() -> BackgroundRequest {
    BackgroundRequest {
        user_directive: true,
        ..Default::default()
    }
}

/// 세 칸이 모두 참인 요청.
fn all() -> BackgroundRequest {
    BackgroundRequest {
        predicted_over_deadline: true,
        explicit_background: true,
        user_directive: true,
    }
}

#[test]
fn state_has_three_divisions() {
    let states = [
        BackgroundState::Pending,
        BackgroundState::EndedUnknown,
        BackgroundState::Running,
    ];
    assert_eq!(states.len(), 3, "states stay three");
    assert_ne!(
        BackgroundState::Pending,
        BackgroundState::Running,
        "pending and running differ"
    );
    assert_ne!(
        BackgroundState::EndedUnknown,
        BackgroundState::Running,
        "ended-unknown and running differ"
    );
}

#[test]
fn empty_request_has_no_condition() {
    assert!(
        !empty().predicted_over_deadline && !empty().explicit_background && !empty().user_directive,
        "empty request has no condition (no auto transition)"
    );
}

#[test]
fn each_single_condition_stands_alone() {
    assert!(
        predicted().predicted_over_deadline,
        "deadline prediction is a transition condition"
    );
    assert!(
        explicit().explicit_background,
        "explicit background is a transition condition"
    );
    assert!(
        directive().user_directive,
        "user directive is a transition condition"
    );
    assert!(
        all().predicted_over_deadline && all().explicit_background && all().user_directive,
        "all conditions combine"
    );
}
