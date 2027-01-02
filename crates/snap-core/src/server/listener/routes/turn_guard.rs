//! 세션별 활성 비동기 턴 레지스트리와 RAII 가드. 동시 턴 경합과 워크스페이스 전환 보호에 씀.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::OnceLock;

/// 실행 중인 비동기 턴의 세션 ID 집합.
static ACTIVE_TURNS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn active_turns() -> &'static Mutex<HashSet<String>> {
    ACTIVE_TURNS.get_or_init(|| Mutex::new(HashSet::new()))
}

/// 현재 실행 중인 비동기 턴이 하나라도 있는지 확인.
pub(super) fn has_active_turns() -> bool {
    active_turns()
        .lock()
        .map(|set| !set.is_empty())
        .unwrap_or(false)
}

/// 지정한 세션에 실행 중인 비동기 턴이 있는지 확인.
pub(super) fn is_turn_active(session_id: &str) -> bool {
    active_turns()
        .lock()
        .map(|set| set.contains(session_id))
        .unwrap_or(false)
}

/// 세션 턴 종료·패닉 시 활성 목록에서 반드시 제거하는 RAII 가드.
pub struct ActiveTurnGuard(String);

impl ActiveTurnGuard {
    /// 지정 세션의 활성 턴 가드를 획득(이미 활성이면 `None`).
    pub fn try_acquire(session_id: &str) -> Option<Self> {
        let mut guard = active_turns().lock().ok()?;
        if guard.insert(session_id.to_owned()) {
            Some(Self(session_id.to_owned()))
        } else {
            None
        }
    }
}

impl Drop for ActiveTurnGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = active_turns().lock() {
            guard.remove(&self.0);
        }
    }
}
