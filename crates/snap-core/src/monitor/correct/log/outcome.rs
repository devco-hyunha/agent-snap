//! 교정 루프 오류를 로그 결과로 낮추는 변환만 맡는 파일.
//! 결과 타입 `CorrectionOutcome`은 형제 파일 `types`가 담음. 여기서는 오류→결과 매핑만 맡음.

use crate::monitor::correct::error::CorrectionError;
use crate::monitor::correct::log::types::CorrectionOutcome;

/// 교정 루프 오류를 결과로 낮춤. 상한 초과만 결과로 표현 가능.
#[must_use]
pub const fn outcome_of(error: CorrectionError) -> CorrectionOutcome {
    match error {
        CorrectionError::LimitExceeded => CorrectionOutcome::LimitExceeded,
    }
}
