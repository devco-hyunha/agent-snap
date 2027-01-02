//! `<snap_state>` 상태 블록 섹션 및 후보 타입 정의.

use crate::context::journal::JournalRow;

/// `<snap_state>` 6종 섹션 분류.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StateSection {
    /// 마지막 사용자 요청(고정 보존).
    LastRequest,

    /// 미해소 도구 오류.
    OpenErrors,

    /// 변경된 파일 목록.
    ChangedFiles,

    /// 확정된 결정.
    Decisions,

    /// 이전 사용자 요청.
    EarlierRequests,

    /// 색인된 출처.
    IndexedSources,
}

impl StateSection {
    /// 섹션 출력 라벨 반환.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::LastRequest => "now",
            Self::OpenErrors => "open_errors",
            Self::ChangedFiles => "changed_files",
            Self::Decisions => "decisions",
            Self::EarlierRequests => "earlier_requests",
            Self::IndexedSources => "indexed_sources",
        }
    }

    /// 고정 섹션을 제외한 일반 섹션 출력 순서.
    pub const BODY_ORDER: [Self; 5] = [
        Self::OpenErrors,
        Self::ChangedFiles,
        Self::Decisions,
        Self::EarlierRequests,
        Self::IndexedSources,
    ];
}

/// 점수와 반복 횟수가 계산된 상태 블록 후보.
#[derive(Debug, Clone)]
pub struct ScoredCandidate {
    /// 소속 섹션.
    pub section: StateSection,

    /// 원본 저널 행.
    pub row: JournalRow,

    /// 동일 키/항목 반복 횟수.
    pub repeat: u32,

    /// 감쇠·반복 보너스가 반영된 최종 점수.
    pub score: f64,
}
