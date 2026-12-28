//! 승인 응답 선택 타입.

/// 승인 응답 선택 결과.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalChoice {
    /// 이번 한 번만 승인.
    Once,
    /// 현재 세션 동안 같은 도구·동작 허용.
    Session,
    /// 거부.
    Reject,
}
