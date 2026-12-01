//! 도구 미지원을 상태 코드 표로 판별함.
//! 본문 글자·`type` 판별은 쓰지 않음.

use crate::agent::fallback::FallbackPoint;
use crate::agent::support::ToolUnsupportedError;
use crate::consts::agent::TOOL_UNSUPPORTED_STATUS_CODES;
use crate::llm::TransportError;

/// 상태 코드가 도구 미지원 표에 있는지 판별함.
pub fn is_tool_unsupported_status(code: u16) -> bool {
    TOOL_UNSUPPORTED_STATUS_CODES.contains(&code)
}

/// 표에 있는 상태 코드만 전환 후보로 옮김.
pub fn fallback_point_of(code: u16) -> Option<FallbackPoint> {
    if is_tool_unsupported_status(code) {
        return Some(FallbackPoint::ToolUnsupported { code });
    }
    None
}

/// 표에 있는 전송 오류만 도구 미지원 오류로 옮김.
pub fn tool_unsupported_of(error: &TransportError) -> Option<ToolUnsupportedError> {
    let TransportError::Status { status, .. } = error else {
        return None;
    };
    let fallback = fallback_point_of(*status)?;
    Some(ToolUnsupportedError {
        code: *status,
        fallback,
    })
}
