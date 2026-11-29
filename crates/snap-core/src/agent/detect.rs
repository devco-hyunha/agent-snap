//! 도구 미지원 판별 로직 자리. 4x 표 판별과 오류 만들기 함수만 담음.
//!
//! 본문 글자·`type` 판별은 쓰지 않는다(결정 25 3번). 선언 우선 규칙의 `auto` 감지 뼈대만 다룸.

use crate::agent::fallback::FallbackPoint;
use crate::agent::support::ToolUnsupportedError;
use crate::consts::agent::TOOL_UNSUPPORTED_STATUS_CODES;
use crate::llm::TransportError;

/// 4x 상태 코드가 도구 미지원 표에 걸리는지 판별함.
pub fn is_tool_unsupported_status(code: u16) -> bool {
    TOOL_UNSUPPORTED_STATUS_CODES.contains(&code)
}

/// 감지 결과를 2안 전환 후보로 옮김. 표 밖 코드는 없음.
pub fn fallback_point_of(code: u16) -> Option<FallbackPoint> {
    if is_tool_unsupported_status(code) {
        return Some(FallbackPoint::ToolUnsupported { code });
    }
    None
}

/// 전송 오류가 도구 미지원 표 코드면 이유 있는 오류로 옮김. 표 밖 오류는 없음.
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
