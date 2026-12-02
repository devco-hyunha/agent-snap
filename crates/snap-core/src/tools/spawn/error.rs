//! 셸 스폰 실패 타입. 시작 실패 원인을 그대로 담음.

use std::io::Error as IoError;

use thiserror::Error;

/// 셸 스폰 실패. 자식을 시작하지 못한 원인만 담음.
#[derive(Debug, Error)]
pub enum SpawnError {
    /// 자식을 시작하지 못함. 셸 이름·작업 폴더·권한 같은 표준 라이브러리 원인을 그대로 밝힘.
    #[error("spawn failed: {reason}")]
    StartFailed {
        /// 표준 라이브러리가 준 원인 본문.
        reason: String,
    },
}

impl SpawnError {
    /// 표준 라이브러리 실패를 원인 본문으로 옮겨 담음.
    pub fn from_io(error: IoError) -> Self {
        Self::StartFailed {
            reason: error.to_string(),
        }
    }
}
