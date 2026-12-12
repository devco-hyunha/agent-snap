//! 세션 상태 확장 시험. 단계 상수와 모드 상태의 기본값 묶음 확인.

use snap_core::consts::plan_mode::AutomationStep;
use snap_core::consts::plan_mode::PlanMode;
use snap_core::tools::SessionState;

/// 기본 세션 상태는 L1 + 일반 모드임.
#[test]
fn session_state_starts_at_level1_normal_mode() {
    let state = SessionState::new();

    assert_eq!(state.step, AutomationStep::Level1, "L1이 기본 단계");
    assert_eq!(state.plan_mode, PlanMode::Off, "기본은 일반 모드");
}

/// L2·L3 상수 값 선언과 판정 로직 없는 담음.
#[test]
fn level2_and_level3_exist_as_constants() {
    let l2 = AutomationStep::Level2;
    let l3 = AutomationStep::Level3;

    assert_ne!(l2, AutomationStep::Level1, "L2 값은 L1과 다름");
    assert_ne!(l3, AutomationStep::Level1, "L3 값은 L1과 다름");
    assert_ne!(l2, l3, "L2·L3은 서로 다른 값");
}

/// 기본값(`Default`)도 같은 값으로 시작함.
#[test]
fn default_matches_explicit_new() {
    let explicit = SessionState::new();
    let default = SessionState::default();

    assert_eq!(explicit, default, "Default와 new()가 같은 값");
}
