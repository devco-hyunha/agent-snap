//! 교정 루프 흐름. 감지 → 스트림 중단 → 전략 적용 → 재시도 상한 조립.
//! 모드 분기와 상한 초과 처리만 맡고, 전략 4종 적용 함수는 밖에서 주입받음.
//! 세션 로그 기록은 `log.rs`가 이 루프 결과를 받아 세션 파일에 남김.

use crate::consts::monitor::CORRECTION_MAX_ATTEMPTS;
use crate::monitor::correct::error::CorrectionError;
use crate::monitor::correct::mode::CorrectionMode;
use crate::monitor::correct::strategies::CorrectionTask;
use crate::monitor::detect::Detection;
use crate::monitor::detect::DetectionHit;

/// 감지 결과를 받아 모드와 상한에 따라 교정 루프를 돌리는 조립체.
#[derive(Debug, Clone)]
pub struct CorrectionLoop {
    /// 교정 동작 모드. 모드별로 감시·자동 교정 여부를 갈음.
    mode: CorrectionMode,

    /// 재시도 상한. 넘으면 사용자에게 알리고 중단.
    max_attempts: u32,
}

impl CorrectionLoop {
    /// 모드와 상만으로 루프를 만듦. 상한은 기본 상수를 씀.
    #[must_use]
    pub fn new(mode: CorrectionMode) -> Self {
        Self {
            mode,
            max_attempts: CORRECTION_MAX_ATTEMPTS,
        }
    }

    /// 모드·상한을 지정해 루프를 만듦. 상한 값은 설정으로 받는다(범주별 전략과 함께).
    #[must_use]
    pub const fn with_limit(mode: CorrectionMode, max_attempts: u32) -> Self {
        Self { mode, max_attempts }
    }

    /// 지금 모드가 자동 교정을 돌리는지 확인.
    #[must_use]
    pub const fn mode(&self) -> CorrectionMode {
        self.mode
    }

    /// 이 루프의 재시도 상한.
    #[must_use]
    pub const fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// 감지 결과를 받아 모드에 따라 처리.
    ///
    /// `DetectOnly`·`Off`는 전략을 적용하지 않고 감지만 돌려줌.
    /// `DetectAndCorrect`는 상한 안이면 전략을 적용하고, 상한을 넘으면 `LimitExceeded`를 돌려줌.
    pub fn run<'a>(
        &self,
        detection: &'a Detection,
        mut apply: impl FnMut(CorrectionTask<'_>) -> bool,
    ) -> Result<Option<&'a DetectionHit>, CorrectionError> {
        let Detection::Found(hit) = detection else {
            return Ok(None);
        };
        if !self.mode.corrects_automatically() {
            // 감지만 모드(완전 끄기는 감시 자체가 돌지 않음): 자동 교정하지 않고 감지만 남김.
            return Ok(Some(hit));
        }
        let Ok(()) = self.try_apply(hit, &mut apply) else {
            return Err(CorrectionError::LimitExceeded);
        };
        Ok(Some(hit))
    }

    /// 상한 안에서 전략 적용을 시도. 적용 실패가 상한을 넘으면 초과 오류.
    fn try_apply(
        &self,
        hit: &DetectionHit,
        apply: &mut impl FnMut(CorrectionTask<'_>) -> bool,
    ) -> Result<(), CorrectionError> {
        for attempt in 1..=self.max_attempts {
            let task = CorrectionTask { hit, attempt };
            if apply(task) {
                return Ok(());
            }
        }
        Err(CorrectionError::LimitExceeded)
    }
}
