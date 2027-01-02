//! 대기 중인 승인 요청 한 건. 열쇠·동작 단위 설명·만료 시각·확정 결과만 담고 전이는 `board`가 맡음.

use std::time::Instant;

use crate::tools::Approval;

/// 대기 중인 승인 요청 한 건의 현재 상태.
#[derive(Debug, Clone, PartialEq)]
pub enum EntryState {
    /// 아직 결정이 오지 않음.
    Waiting,

    /// 결정이 확정됨(승인·거부·만료).
    Decided(Approval),
}

/// 대기 중인 승인 요청 한 건. 만료 시각은 등록 시각에 승인 기한을 더해 정함.
#[derive(Debug, Clone)]
pub struct Entry {
    /// 이 건이 속한 세션 ID 문자열. 세션 단위 회신이 자기 세션 건만 고르는 기준.
    pub session_id: String,

    /// 확인 요청 동작 단위 설명.
    pub description: String,

    /// 만료 시각. 등록 시각에 승인 기한을 더해 정함.
    pub expires_at: Instant,

    /// 현재 상태.
    pub state: EntryState,

    /// 사용자가 승인·거부·질문 회신에 남긴 메모(선택).
    pub note: Option<String>,
}

impl Entry {
    /// 만료 시각이 지났는지. 결정이 확정된 건은 만료로 보지 않음.
    #[must_use]
    pub fn is_expired(&self) -> bool {
        matches!(self.state, EntryState::Waiting) && Instant::now() >= self.expires_at
    }

    /// 대기 중인지. 결정 전이고 만료되지 않은 건만 참.
    #[must_use]
    pub fn is_pending(&self) -> bool {
        matches!(self.state, EntryState::Waiting) && !self.is_expired()
    }
}
