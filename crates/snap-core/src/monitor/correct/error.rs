//! 교정 루프 오류 타입. 재시도 상한 초과만 드러냄.

use thiserror::Error;

use crate::locale::monitor::CORRECTION_LIMIT_EXCEEDED;

/// 교정 루프 실패. 상한 초과가 유일.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CorrectionError {
    /// 재시도 상한 초과. 사용자에게 알리고 중단함(2026-12-16 결정).
    #[error("{CORRECTION_LIMIT_EXCEEDED}")]
    LimitExceeded,
}
