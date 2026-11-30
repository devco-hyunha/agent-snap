//! `http` 값을 재시도 판단 설정으로 옮김.

use std::time::Duration;

use crate::config::types::HttpSettings;
use crate::llm::retry::RetrySettings;

/// 초 초값 상한 경계. 이 이상은 시간·정수 최댓값.
const MAX_SECONDS_BOUND: f64 = 1e10;

/// 설정 `http`에서 재시도 판단 설정만 옮김.
/// 판단은 이 설정만 받고 `HttpSettings`는 받지 않음.
pub fn retry_settings_of(settings: &HttpSettings) -> RetrySettings {
    RetrySettings {
        max_retries: settings.retries,
        backoff_min: seconds_duration(settings.backoff_min),
        backoff_max: seconds_duration(settings.backoff_max),
        retry_after_max: seconds_integer(settings.retry_after_max),
    }
}

/// 초 초값을 `Duration`으로 옮김. 0 미만은 0.
fn seconds_duration(seconds: f64) -> Duration {
    if !seconds.is_finite() || seconds >= MAX_SECONDS_BOUND {
        return Duration::MAX;
    }
    Duration::from_secs_f64(seconds.max(0.0))
}

/// 초 초값을 정수로 옮김. 0 미만은 0.
fn seconds_integer(seconds: f64) -> u64 {
    let rounded = seconds.max(0.0).round();
    if rounded >= MAX_SECONDS_BOUND {
        return u64::MAX;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let value = rounded as u64;
    value
}
