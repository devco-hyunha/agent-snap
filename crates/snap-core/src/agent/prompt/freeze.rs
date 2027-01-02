//! 세션별 첫 턴 시스템 프롬프트 동결 캐시.
//! 동일 세션에서 모드가 바뀌지 않으면 첫 턴 규범 스냅샷을 재사용.

use std::collections::HashMap;
use std::sync::Mutex;

/// 세션별 동결된 규범 본문과 조립 시점 모드.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FrozenEntry {
    /// 조립 당시 Plan 모드 여부.
    plan_mode: bool,

    /// 동결된 시스템 규범 본문.
    norms: String,
}

/// 세션별 시스템 프롬프트 동결 보드.
#[derive(Debug, Default)]
pub struct PromptFreezeBoard {
    /// 세션 ID → 동결 항목.
    entries: Mutex<HashMap<String, FrozenEntry>>,
}

impl PromptFreezeBoard {
    /// 빈 동결 보드 생성.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 동결 항목이 있고 모드가 같으면 반환, 없으면 조립 함수로 새로 동결.
    pub fn get_or_freeze<F>(&self, session_id: &str, plan_mode: bool, build: F) -> String
    where
        F: FnOnce() -> String,
    {
        if let Ok(guard) = self.entries.lock()
            && let Some(entry) = guard.get(session_id)
            && entry.plan_mode == plan_mode
        {
            return entry.norms.clone();
        }
        let norms = build();
        if let Ok(mut guard) = self.entries.lock() {
            guard.insert(
                session_id.to_owned(),
                FrozenEntry {
                    plan_mode,
                    norms: norms.clone(),
                },
            );
        }
        norms
    }

    /// 세션 종료·삭제 시 동결 항목 제거.
    pub fn remove(&self, session_id: &str) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.remove(session_id);
        }
    }
}
