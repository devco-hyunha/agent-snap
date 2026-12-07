//! 체크포인트 목록 상태. 배치 상태 저장 구조(03-10 `SessionState`)의 확장 한곳 정본.
//!
//! 저장 단위는 그림자 저장소 커밋 식별자 하나이고, 보존 개수 상한을 넘기면
//! 오래된 것부터 버린다(무제한 보존 금지). 상태 스냅샷 값은 `summary`가 맡음.
//! 스레드 사이에서 함께 쓰이므로 잠금 칸을 씀.

use std::sync::Mutex;

use crate::consts::checkpoint::CHECKPOINT_KEEP_LIMIT;
use crate::tools::checkpoint::summary::CheckpointSummary;

/// 체크포인트 커밋 목록 한곳 정본. 등록 순서대로 모으고 상한을 넘기면 앞부분부터 버림.
#[derive(Default)]
pub struct CheckpointStore {
    /// 새 기록이 뒤에 쌓이는 커밋 식별자 목록.
    commits: Mutex<Vec<String>>,
}

impl CheckpointStore {
    /// 빈 목록으로 시작.
    pub fn new() -> Self {
        Self::default()
    }

    /// 커밋 식별자 하나를 목록 끝에 기록. 상한을 넘으면 오래된 것부터 버림.
    ///
    /// 잠금이 풀린 경우는 조용히 건너뜀(호출부가 원인을 밝힘).
    pub fn record(&self, commit: String) {
        let Ok(mut commits) = self.commits.lock() else {
            return;
        };
        commits.push(commit);
        let excess = commits.len().saturating_sub(CHECKPOINT_KEEP_LIMIT);
        if excess > 0 {
            commits.drain(..excess);
        }
    }

    /// 목록 사본을 기록 순서대로 돌려줌.
    pub fn snapshot(&self) -> Vec<String> {
        self.commits
            .lock()
            .map(|commits| commits.clone())
            .unwrap_or_default()
    }

    /// 직전 기록(가장 최근 커밋 식별자). 목록이 비면 없음.
    pub fn latest(&self) -> Option<String> {
        self.commits.lock().ok()?.last().cloned()
    }

    /// 모인 커밋 수.
    pub fn len(&self) -> usize {
        self.commits
            .lock()
            .map(|commits| commits.len())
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
