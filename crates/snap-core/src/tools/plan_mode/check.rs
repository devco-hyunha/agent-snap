//! 계획 모드 도구 거부 판정. 도구 트레이트의 쓰기 여부 칸 하나로 걸러냄.

use crate::consts::plan_mode::PlanMode;

/// 계획 모드에서 실행을 막을 도구인지 판정. 쓰거나 실행하는 도구면 참.
pub const fn is_blocked(mode: PlanMode, writes: bool) -> bool {
    mode.is_on() && writes
}
