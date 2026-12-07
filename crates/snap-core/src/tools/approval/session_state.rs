//! 세션 상태 저장 데이터 타입. 자동화 단계와 모드 상태를 한곳에 담음.
//! 03-6 백그라운드 구조(상태·이유를 함께 담는 관례)를 따라 단계·모드 칸만 늘린 확장 골격.
//! 03-11에서 체크포인트 목록 요약 칸을 더했다(목록 한곳 정본은 `tools::checkpoint`).

use crate::consts::plan_mode::AutomationStep;
use crate::consts::plan_mode::PlanMode;
use crate::tools::checkpoint::CheckpointStore;
use crate::tools::checkpoint::CheckpointSummary;

/// 세션 상태 한 건. 자동화 단계, 계획 모드, 체크포인트 요약을 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionState {
    /// 자동화 단계. 03은 L1만 판정에 씀(L2·L3는 06 배치 항목).
    pub step: AutomationStep,

    /// 계획 모드 상태. 열려 있으면 쓰기·명령 도구 거부.
    pub plan_mode: PlanMode,

    /// 체크포인트 목록 요약(개수·직전 커밋). 03-11 배치 상태 확장 칸.
    pub checkpoints: CheckpointSummary,
}

impl SessionState {
    /// 기본 상태(L1 + 일반 모드 + 빈 체크포인트 목록).
    pub const fn new() -> Self {
        Self {
            step: AutomationStep::Level1,
            plan_mode: PlanMode::Off,
            checkpoints: CheckpointSummary {
                count: 0,
                latest: None,
            },
        }
    }

    /// 체크포인트 목록 현재 값으로 상태의 체크포인트 칸을 갱신함.
    pub fn refresh_checkpoints(&mut self, store: &CheckpointStore) {
        self.checkpoints = store.summary();
    }
}
