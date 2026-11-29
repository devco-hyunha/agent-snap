//! 2안 전환 후보 타입 자리. 감지 결과 필드만 담음. 조립 로직은 03-4 몫.

/// 2안 전환 후보로 남기는 감지 결과.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackPoint {
    /// 4x 상태 코드로 도구 미지원을 감지함.
    ToolUnsupported {
        /// 서버가 낸 HTTP 상태 코드.
        code: u16,
    },

    /// 도구 호출 없는 텍스트 응답을 한 번 봄. 전환 확정은 2회 연속에서 한다(03-4).
    NoToolCallText,
}
