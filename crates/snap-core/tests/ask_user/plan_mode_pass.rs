//! 계획 모드 통과 시험. `ask_user`는 쓰기·실행 도구가 아니므로 계획 모드에서 거부되지 않음을 확인한다.

use snap_core::consts::plan_mode::PlanMode;
use snap_core::tools::plan_mode::is_blocked;

use snap_core::tools::AskUser;
use snap_core::tools::Tool;

/// 계획 모드에서 `ask_user`는 통과(읽기·검색 성질). 쓰기 여부가 참이 아니기 때문.
#[test]
fn ask_user_passes_plan_mode() {
    let tool = AskUser;
    assert!(
        !tool.executes_writes(),
        "ask_user is not a write or command tool"
    );
    assert!(
        !is_blocked(PlanMode::On, tool.executes_writes()),
        "plan mode does not block ask_user"
    );
}
