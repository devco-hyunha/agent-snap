//! 승인 결과 타입 자리. 세 값만 담음.

/// 도구 실행 승인 결과. 승인·거부·만료.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    /// 확인자가 승인함.
    Approved,

    /// 확인자가 거부함.
    Rejected,

    /// 응답 기한을 넘김. 03-6에서 정한 기본 300초 기준.
    Expired,
}

impl Approval {
    /// 승인 여부. `Approved`일 때만 참.
    pub const fn is_allowed(self) -> bool {
        matches!(self, Self::Approved)
    }
}
