//! 재시도 횟수·백오프 계산. 실제 잠자기는 전송 쪽.
//! 상한은 `backoff_min × 2^(시도-1)`과 `backoff_max` 중 작은 값.

use std::time::Duration;

use crate::llm::retry::random::RandomSource;
use crate::llm::retry::settings::RetrySettings;

/// 시도마다 기본값에 곱하는 배율.
const BACKOFF_MULTIPLIER: u64 = 2;

/// 상한: `backoff_min × 2^(시도-1)`과 `backoff_max` 중 작은 값.
/// 시도 1은 기본값 그대로. 곱셈은 포화 연산.
pub fn backoff_cap(attempt: u64, settings: &RetrySettings) -> Duration {
    let scaled = scaled_backoff(attempt, settings.backoff_min);
    scaled.min(settings.backoff_max)
}

/// Full Jitter 대기: 0 이상 상한 이하의 균등 무작위.
pub fn full_jitter_wait(
    attempt: u64,
    settings: &RetrySettings,
    rng: &mut dyn RandomSource,
) -> Duration {
    let cap = backoff_cap(attempt, settings);
    let max_nanos = nanos_to_u64(cap.as_nanos());
    let nanos = rng.next_inclusive(max_nanos);
    Duration::from_nanos(nanos)
}

/// 시도 횟수가 최대 재시도 횟수를 넘었는지.
/// 첫 요청은 시도 1. 최대 재시도 `max_retries`면 시도 `max_retries + 1`까지.
pub fn is_attempt_limit_exceeded(attempt: u64, max_retries: u64) -> bool {
    let last_allowed_attempt = max_retries.saturating_add(1);
    attempt > last_allowed_attempt
}

/// `backoff_min × 2^(시도-1)`을 나노초로 계산.
fn scaled_backoff(attempt: u64, base: Duration) -> Duration {
    let exponent = u32::try_from(attempt.saturating_sub(1)).unwrap_or(u32::MAX);
    let factor = u128::from(BACKOFF_MULTIPLIER.saturating_pow(exponent));
    let nanos = base.as_nanos().saturating_mul(factor);
    Duration::from_nanos(nanos_to_u64(nanos))
}

/// `u128` 나노초를 `u64`로 조임.
fn nanos_to_u64(nanos: u128) -> u64 {
    u64::try_from(nanos).unwrap_or(u64::MAX)
}
