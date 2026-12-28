//! 체크포인트 목록 상태. 배치 상태 저장 구조(`SessionState`)의 확장 한곳 정본.
//! 저장 단위는 커밋 식별자와 선택 턴 인덱스이고, 보존 개수 상한을 넘으면 오래된 것부터 버림.

use std::sync::Mutex;

use crate::consts::checkpoint::CHECKPOINT_KEEP_LIMIT;
use crate::tools::checkpoint::summary::CheckpointSummary;

/// 체크포인트 기록 한 건. 커밋 식별자와 기록 시점 턴 인덱스를 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointEntry {
    /// 그림자 저장소 커밋 식별자.
    pub commit: String,
    /// 기록 시점의 턴 인덱스(선택).
    pub turn_index: Option<u64>,
}

/// 체크포인트 커밋 목록 한곳 정본. 등록 순서대로 모으고 상한을 넘기면 앞부분부터 버림.
#[derive(Default)]
pub struct CheckpointStore {
    /// 새 기록이 뒤에 쌓이는 항목 목록.
    entries: Mutex<Vec<CheckpointEntry>>,
}

impl CheckpointStore {
    /// 빈 목록으로 시작.
    pub fn new() -> Self {
        Self::default()
    }

    /// 커밋 식별자 하나를 목록 끝에 기록. 상한을 넘으면 오래된 것부터 버림.
    pub fn record(&self, commit: String) {
        self.record_with_turn(commit, None);
    }

    /// 커밋 식별자와 턴 인덱스를 함께 목록 끝에 기록.
    pub fn record_with_turn(&self, commit: String, turn_index: Option<u64>) {
        let Ok(mut entries) = self.entries.lock() else {
            return;
        };
        entries.push(CheckpointEntry { commit, turn_index });
        let excess = entries.len().saturating_sub(CHECKPOINT_KEEP_LIMIT);
        if excess > 0 {
            entries.drain(..excess);
        }
    }

    /// 커밋 식별자 사본을 기록 순서대로 돌려줌.
    pub fn snapshot(&self) -> Vec<String> {
        self.entries
            .lock()
            .map(|entries| entries.iter().map(|e| e.commit.clone()).collect())
            .unwrap_or_default()
    }

    /// 기록 항목 전체 사본을 기록 순서대로 돌려줌.
    pub fn entries_snapshot(&self) -> Vec<CheckpointEntry> {
        self.entries
            .lock()
            .map(|entries| entries.clone())
            .unwrap_or_default()
    }

    /// 직전 기록(가장 최근 커밋 식별자). 목록이 비면 없음.
    pub fn latest(&self) -> Option<String> {
        self.entries.lock().ok()?.last().map(|e| e.commit.clone())
    }

    /// 직전 기록에 담긴 턴 인덱스. 없거나 비면 없음.
    pub fn latest_turn_index(&self) -> Option<u64> {
        self.entries.lock().ok()?.last().and_then(|e| e.turn_index)
    }

    /// 모인 커밋 수.
    pub fn len(&self) -> usize {
        self.entries
            .lock()
            .map(|entries| entries.len())
            .unwrap_or_default()
    }

    /// 비어 있는지.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 상태 저장 구조에 실을 요약 값(개수·직전 커밋)을 만듦.
    pub fn summary(&self) -> CheckpointSummary {
        CheckpointSummary {
            count: self.len(),
            latest: self.latest(),
        }
    }
}
