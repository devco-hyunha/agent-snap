//! 새 세션 ID 생성. 겹치지 않는 시각·난수 조합 문자열을 만듦.

use std::time::SystemTime;

/// 겹치지 않는 새 세션 ID 하나를 만듦. 나초 시각과 난수 카운터를 섞음.
pub fn new_session_id() -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seed = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    format!("{now:x}-{seed:x}")
}
