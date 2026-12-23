//! 쌓인 이벤트에서 커서 이후만 고르는 자리. 커서 권위는 `after` 번호 하나로만 둔다.
//! 헤더 값 해석은 `live_header.rs`가 맡고, 서식은 `live_format.rs`가 맡음.

use crate::server::stream::live_contract::LiveEvent;

/// 커서 이후 남은 이벤트와 그 첫 이벤트의 `after` 번호. 남은 게 없으면 빈 목록.
/// 클라이언트가 이미 받은 마지막 번호가 `cursor`라서 그 번호 자체는 다시 보내지 않음.
/// 쌓인 목록 앞 번호(`first_after`)에서 커서 다음 자리까지 건너뛴 뒤 나머지를 돌려줌.
#[must_use]
pub fn after_cursor(cursor: u64, first_after: u64, events: &[LiveEvent]) -> (u64, Vec<LiveEvent>) {
    let already_seen = cursor.saturating_sub(first_after - 1);
    let skipped = usize::try_from(already_seen).unwrap_or(usize::MAX);
    let pending: Vec<LiveEvent> = events.iter().skip(skipped).cloned().collect();
    (first_after.saturating_add(already_seen), pending)
}
