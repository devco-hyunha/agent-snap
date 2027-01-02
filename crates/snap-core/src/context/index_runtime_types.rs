//! 지시 파일 색인 런타임 보드 상태·결과 타입 정의.

use crate::agent::instruction_index::IndexChange;
use crate::agent::instruction_index::LastGood;
use crate::agent::instruction_index::SessionOverride;
use crate::agent::instruction_index::Snapshot;

/// 세션별 지시 파일 색인 런타임 상태.
#[derive(Default)]
pub(super) struct SessionIndexState {
    /// 직전 요청 경계 스냅샷.
    pub snapshot: Option<Snapshot>,
    /// 마지막 정상 조립 색인.
    pub last_good: LastGood,
    /// 세션 단위 토글 강제 값.
    pub override_flag: SessionOverride,
}

/// 요청 경계 색인 동기화 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexBoundarySync {
    /// 색인 활성화 여부.
    pub enabled: bool,
    /// 감지된 지시 파일 변경 목록.
    pub changes: Vec<IndexChange>,
    /// 압축·누락으로 재주입이 필요한지 여부.
    pub reinject_needed: bool,
    /// 주입할 최신 색인 본문(비활성·빈 목록이면 없음).
    pub index_text: Option<String>,
}
