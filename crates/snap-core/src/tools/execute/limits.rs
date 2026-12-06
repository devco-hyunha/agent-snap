//! `execute` 스크립트 실행 한도 값. 시간·메모리·스택 한도 한곳 정본.

use std::time::Duration;

use crate::consts::execute::SCRIPT_MAX_STACK_BYTES;
use crate::consts::execute::SCRIPT_MEMORY_LIMIT_BYTES;

/// 스크립트 실행 한도 값. 시간·메모리·스택 세 칸.
///
/// 제품 경로는 설정 시간과 상수 메모리·스택을 씀.
#[derive(Debug, Clone, Copy)]
pub struct ScriptLimits {
    /// 스크립트 시간 상한 초.
    pub timeout_seconds: u64,

    /// 메모리 상한 바이트.
    pub memory_bytes: usize,

    /// 스택 상한 바이트.
    pub stack_bytes: usize,
}

impl ScriptLimits {
    /// 상수 메모리·스택에 시간만 설정값으로 채움. 제품 경로 기본값.
    pub const fn from_timeout(timeout_seconds: u64) -> Self {
        Self {
            timeout_seconds,
            memory_bytes: SCRIPT_MEMORY_LIMIT_BYTES,
            stack_bytes: SCRIPT_MAX_STACK_BYTES,
        }
    }

    /// 시간 상한을 `Duration`으로 바꿈.
    pub const fn timeout(self) -> Duration {
        Duration::from_secs(self.timeout_seconds)
    }
}
