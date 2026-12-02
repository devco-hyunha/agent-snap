//! 승인 결과 타입. 승인·거부·만료·미주입·취소. 승인 응답 값의 한곳 정본.

/// 도구 실행 승인 결과.
/// `Expired`·`Missing`·`Cancelled`는 모두 거부로만 다룸.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    /// 확인자가 승인함.
    Approved,

    /// 확인자가 거부함.
    Rejected,

    /// 응답 기한을 넘김. 기본 300초.
    Expired,

    /// 승인자가 주입되지 않았거나 비대화형. 기다리지 않고 거부로 봄.
    Missing,

    /// 루프 취소를 받아 승인이 중단됨.
    Cancelled,
}

impl Approval {
    /// 승인 여부. `Approved`일 때만 참.
    pub const fn is_allowed(self) -> bool {
        matches!(self, Self::Approved)
    }
}
