//! 계획 모드 상수. 자동화 단계 값과 계획 모드 상태의 한곳 정본.

/// 자동화 단계 값. 03은 L1만 구현하고 L2·L3 판정은 06 배치 항목.
/// 판정 로직은 두지 않고 값 상수와 자리만 둔다(결정 23).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutomationStep {
    /// L1: 명령·쓰기마다 확인.
    #[default]
    Level1,

    /// L2: 규칙 테이블 판정. 06 배치 항목.
    Level2,

    /// L3: 무인. 06 배치 항목.
    Level3,
}

/// 계획 모드 상태. 열려 있으면 쓰기·명령 도구를 거부하고,
/// 승인 규칙과 별개로 동작한다(모드가 열려도 쓰기는 열리지 않음).
/// 원자 칸에 담아 쓰려고 정수 표현을 단다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum PlanMode {
    /// 계획 모드. 읽기·검색 도구만 통과.
    On = 1,

    /// 일반 모드. 도구 실행은 승인 경로를 탐.
    #[default]
    Off = 0,
}

impl PlanMode {
    /// 계획 모드가 열려 있는지.
    pub const fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}
