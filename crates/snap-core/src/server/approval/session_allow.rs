//! 세션 단위 허용 캐시, 영속 패턴 허용 목록, 거부 피드백 메모 저장소.
//! `AsyncRuleApprover`의 `Deny` 규칙이 먼저 평가된 뒤에만 조회되므로 `Deny > Ask > Allow`를 보장함.

use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::OnceLock;

use crate::server::approval::pattern_store::persist_pattern;

static SESSION_ALLOWS: OnceLock<Mutex<HashMap<String, HashSet<String>>>> = OnceLock::new();
static PATTERN_ALLOWS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
static DENY_NOTES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn session_allows() -> &'static Mutex<HashMap<String, HashSet<String>>> {
    SESSION_ALLOWS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn pattern_allows() -> &'static Mutex<HashSet<String>> {
    PATTERN_ALLOWS.get_or_init(|| Mutex::new(HashSet::new()))
}

fn deny_notes() -> &'static Mutex<HashMap<String, String>> {
    DENY_NOTES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 해당 세션에서 동일한 승인 설명을 자동 허용하도록 기록.
pub fn remember_session_allow(session_id: &str, description: &str) {
    if let Ok(mut map) = session_allows().lock() {
        map.entry(session_id.to_owned())
            .or_default()
            .insert(description.to_owned());
    }
}

/// 해당 세션에 이미 허용 기록이 있는지 확인.
#[must_use]
pub fn is_session_allowed(session_id: &str, description: &str) -> bool {
    session_allows()
        .lock()
        .ok()
        .and_then(|map| map.get(session_id).map(|set| set.contains(description)))
        .unwrap_or(false)
}

/// 안전 검증을 통과한 패턴을 메모리와 디스크 허용 목록에 영속 기록.
pub fn remember_pattern_allow(description: &str) {
    if let Ok(mut set) = pattern_allows().lock() {
        set.insert(description.to_owned());
    }
    persist_pattern(description);
}

/// 저장된 패턴 목록을 메모리 허용 집합에 로드.
pub fn seed_pattern_allows(patterns: Vec<String>) {
    if let Ok(mut set) = pattern_allows().lock() {
        for p in patterns {
            set.insert(p);
        }
    }
}

/// 메모리 허용 패턴 집합을 주어진 목록으로 교체(패턴 삭제 동기화용).
pub fn replace_pattern_allows(patterns: Vec<String>) {
    if let Ok(mut set) = pattern_allows().lock() {
        set.clear();
        for p in patterns {
            set.insert(p);
        }
    }
}

/// 전역 허용 패턴에 일치하는지 확인.
#[must_use]
pub fn is_pattern_allowed(description: &str) -> bool {
    pattern_allows()
        .lock()
        .map(|set| set.contains(description))
        .unwrap_or(false)
}

/// 거부 시 사용자가 남긴 피드백 메모를 도구 거부 메시지 전달용으로 보관.
pub fn remember_deny_note(description: &str, note: &str) {
    if let Ok(mut map) = deny_notes().lock() {
        map.insert(description.to_owned(), note.to_owned());
    }
}

/// 보관된 거부 피드백 메모를 꺼내 모델 오류 본문에 포함할 수 있게 반환.
#[must_use]
pub fn take_deny_note(description: &str) -> Option<String> {
    deny_notes()
        .lock()
        .ok()
        .and_then(|mut map| map.remove(description))
}
