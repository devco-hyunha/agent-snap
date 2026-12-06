//! 백그라운드 점검 시각 계산. 등록 시각에 점검 주기를 더해 다음 점검 시각을 만듦.
//! 시각 값은 `Clock` 트레이트로만 받아 시험은 가짜 시계로 확인함.

/// 등록 시점의 다음 점검 시각 계산.
/// 계산은 `등록 시각 + 점검 주기` 하나고, 0 주기는 받지 않는 쪽(검증)에서 걸러짐.
pub fn next_check_seconds(registered_at: u64, interval_seconds: u64) -> u64 {
    registered_at.saturating_add(interval_seconds)
}

/// 점검 시각에 도달했는지 판별. 항목의 점검 시각(`check_at`)이 기준이고 지금 시각과 비교함.
/// 주기는 여기서 더하지 않음: `check_at`이 이미 「등록 시각 + 주기」라 계산은 `next_check_seconds` 한 곳.
pub const fn is_due(check_at: u64, now_seconds: u64) -> bool {
    now_seconds >= check_at
}
