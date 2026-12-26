//! 쌓인 이벤트에서 커서 이후만 고르는 자리. 커서 권위는 `after` 번호 하나로만 둔다.
//! 헤더 값 해석은 `live_header.rs`가 맡고, 서식은 `live_format.rs`가 맡음.

use crate::server::stream::live_contract::LiveEvent;

/// 커서 이후 남은 이벤트와 그 첫 이벤트의 `after` 번호. 남은 게 없으면 빈 목록.
/// 클라이언트가 이미 받은 마지막 번호가 `cursor`라서 그 번호 자체는 다시 보내지 않음.
/// 목록 번호는 `first_after`부터 한 칸씩 이어가므로, 커서와 같거나 작은 칸
/// (`cursor - first_after + 1`개)만 건너뛴 뒤 나머지를 돌려줌.
/// 커서가 목록 앞보다 작으면(한도로 밀려 나간 자리) 건너뛸 것이 없어 목록 앞부터 전부 보냄.
/// 건너뛴 자리가 목록보다 길면 빈 목록이고, 첫 번호는 목록 끝 다음 번호 자리.
#[must_use]
pub fn after_cursor(cursor: u64, first_after: u64, events: &[LiveEvent]) -> (u64, Vec<LiveEvent>) {
    // 커서가 목록 앞에 있으면(한도로 밀려 나간 자리) 건너뛸 것이 없다.
    let skip = if cursor >= first_after {
        usize::try_from(cursor - first_after + 1).unwrap_or(usize::MAX)
    } else {
        0
    };
    let pending: Vec<LiveEvent> = events.iter().skip(skip).cloned().collect();
    // 목록 번호(first_after + 인덱스) 그대로. 남은 게 없으면 끝 다음 번호 자리.
    let passed = skip.min(events.len());
    let pending_after = first_after.saturating_add(u64::try_from(passed).unwrap_or(u64::MAX));
    (pending_after, pending)
}
