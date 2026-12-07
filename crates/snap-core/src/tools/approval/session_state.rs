//! 세션 상태 저장 데이터 타입. 자동화 단계와 모드 상태를 한곳에 담음.
//! 03-6 백그라운드 구조(상태·이유를 함께 담는 관례)를 따라 단계·모드 칸만 늘린 확장 골격.

use crate::consts::plan_mode::AutomationStep;
use crate::consts::plan_mode::PlanMode;

/// 세션 상태 한 건. 자동화 단계와 계획 모드 상태를 함께 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SessionState {
    /// 자동화 단계. 03은 L1만 판정에 씀(L2·L3는 06 배치 항목).
    pub step: AutomationStep,

    /// 계획 모드 상태. 열려 있으면 쓰기·명령 도구 거부.
    pub plan_mode: PlanMode,
}

impl SessionState {
    /// 기본 상태(L1 + 일반 모드).
    pub const fn new() -> Self {
        Self {
            step: AutomationStep::Level1,
            plan_mode: PlanMode::Off,
        }
    }
}
