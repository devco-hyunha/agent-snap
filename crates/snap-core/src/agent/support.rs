//! 도구 미지원 오류 타입 자리. 필드와 표시 구현만 담음. 판별 로직은 `detect.rs`가 맡음.

use thiserror::Error;

use crate::agent::fallback::FallbackPoint;
use crate::locale::agent::TOOL_UNSUPPORTED;

/// 도구 미지원 감지 실패. 서버가 낸 4x 코드와 전환 후보 값만 담음.
#[derive(Debug, Error, PartialEq)]
#[error("{TOOL_UNSUPPORTED}: {code}")]
pub struct ToolUnsupportedError {
    /// 서버가 낸 HTTP 상태 코드.
    pub code: u16,

    /// 2안 전환 후보로 남기는 감지 결과.
    pub fallback: FallbackPoint,
}
