//! 루프 전환 판단에 쓰는 감지 결과 타입.

/// 루프를 멈출 때 전환 판단에 쓰는 감지 결과.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackPoint {
    /// 4x 상태 코드로 도구 미지원을 감지함.
    ToolUnsupported {
        /// 서버가 낸 HTTP 상태 코드.
        code: u16,
    },

    /// 도구 호출 없는 텍스트 응답 1회.
    /// 전환 확정은 2회 연속일 때만.
    NoToolCallText,
}
