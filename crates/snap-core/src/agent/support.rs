//! 도구 미지원 오류 타입.
//! 판별 로직은 `detect.rs`.

use thiserror::Error;

use crate::agent::fallback::FallbackPoint;
use crate::locale::agent::TOOL_UNSUPPORTED;

/// 도구 미지원 감지 실패.
#[derive(Debug, Error, PartialEq)]
#[error("{TOOL_UNSUPPORTED}: {code}")]
pub struct ToolUnsupportedError {
    /// 서버가 낸 HTTP 상태 코드.
    pub code: u16,

    /// 전환 후보로 남기는 감지 결과.
    pub fallback: FallbackPoint,
}
