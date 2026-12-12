//! 계획 모드 상태 왕복 시험. 기본 닫힘·진입·해제를 한 경유에서 확인.

use snap_core::consts::plan_mode::PlanMode;

use crate::materials::AlwaysApprove;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_with;

/// 기본 상태는 일반 모드(닫힘). 진입과 해제는 한 칸에서 왕복함.
#[test]
fn plan_mode_state_round_trip() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_with(
        workspace.dir(),
        workspace.config_dir(),
        &config,
        &AlwaysApprove,
        workspace.background(),
        PlanMode::Off,
    );

    assert_eq!(
        context.plan_mode(),
        PlanMode::Off,
        "context starts in normal mode"
    );
    let before_enter = context.swap_plan_mode(PlanMode::On);
    assert_eq!(before_enter, PlanMode::Off, "enter reports the prior mode");
    assert_eq!(context.plan_mode(), PlanMode::On, "mode is on after enter");
    let before_exit = context.swap_plan_mode(PlanMode::Off);
    assert_eq!(before_exit, PlanMode::On, "exit reports the prior mode");
    assert_eq!(context.plan_mode(), PlanMode::Off, "mode is off after exit");
}
