//! 헬스 대기 실패 오류 타입.

use thiserror::Error;

use crate::llm::TransportError;
use crate::locale::run::RUN_HEALTH_CANCELLED;
use crate::locale::run::RUN_HEALTH_TIMEOUT;

/// 헬스 대기 실패.
#[derive(Debug, Error, PartialEq)]
pub enum HealthError {
    /// 설정 시간 안에 헬스가 200이 안 됨.
    #[error("{RUN_HEALTH_TIMEOUT}: {seconds}s")]
    Timeout {
        /// 대기한 초.
        seconds: f64,
    },

    /// 요청 취소를 받음.
    #[error("{RUN_HEALTH_CANCELLED}")]
    Cancelled,

    /// 헬스 클라이언트 조립에 실패함.
    #[error(transparent)]
    Transport(
        /// 클라이언트 조립이 낸 전송 오류.
        #[from]
        TransportError,
    ),
}
