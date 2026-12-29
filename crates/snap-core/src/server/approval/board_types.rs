//! 승인 대기 보드 오류·열쇠 타입 정의.

use crate::tools::Approval;

/// 대기 중인 승인 요청 한 건의 열쇠.
pub type Key = String;

/// 결정 요청 실패 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecideError {
    /// 열쇠에 맞는 대기 건이 없음.
    NotFound,
    /// 이미 결정이 확정된 요청.
    AlreadyDecided(Approval),
}

/// 등록 요청 실패 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterError {
    /// 잠금을 못 잡음.
    Locked,
    /// 대기 한도를 넘음.
    LimitExceeded,
}
