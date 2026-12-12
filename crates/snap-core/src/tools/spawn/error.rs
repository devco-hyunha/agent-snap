//! 셸 스폰·트리 종료 실패 타입. 표준 라이브러리가 준 원인을 그대로 담음.

use std::io::Error as IoError;

use thiserror::Error;

/// 셸 스폰·트리 종료 실패. 표준 라이브러리 원인을 본문으로 담음.
#[derive(Debug, Error)]
pub enum SpawnError {
    /// 실패가 일어난 자리. 시작과 종료 둘 다를 담음.
    #[error("spawn failed: {reason}")]
    Failed {
        /// 표준 라이브러리가 준 원인 본문.
        reason: String,
    },
}

impl SpawnError {
    /// 표준 라이브러리 실패를 원인 본문으로 옮겨 담음.
    pub fn from_io(error: IoError) -> Self {
        Self::Failed {
            reason: error.to_string(),
        }
    }
}
