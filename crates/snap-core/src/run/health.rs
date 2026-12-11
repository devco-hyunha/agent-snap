//! 루프 시작 전 헬스 대기. `/v1/health`가 200이 될 때까지 폴링.
//! 404는 헬스 경로가 없는 서버(스트라 원격 등)로 간주해 즉시 통과.
//! 401·503은 준비 중으로 보고 계속 대기. 결정 19의 상시 폴링과는 별개.

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::config::types::HttpSettings;
use crate::consts::defaults::HEALTH_BUSY_STATUS;
use crate::consts::defaults::HEALTH_MISSING_STATUS;
use crate::llm::build_health_client;
use crate::llm::health_url;
use crate::run::health_error::HealthError;

/// 엔드포인트 주소가 헬스가 200이 될 때까지 기다림.
/// 200 또는 404(헬스 경로 없음)면 통과, 설정 시간 안에 못 기다리면 실패, 취소되면 취소.
pub async fn wait_until_healthy(
    base_url: &str,
    settings: &HttpSettings,
    cancel: &CancellationToken,
) -> Result<(), HealthError> {
    let client = build_health_client(settings)?;
    let url = health_url(base_url);
    let wait = Duration::from_secs_f64(settings.health_wait_seconds);
    let poll = Duration::from_secs_f64(settings.health_poll_seconds);
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        if tokio::time::Instant::now() >= deadline {
            return Err(HealthError::Timeout {
                seconds: settings.health_wait_seconds,
            });
        }
        let sent = tokio::select! {
            () = cancel.cancelled() => return Err(HealthError::Cancelled),
            sent = tokio::time::timeout(
                Duration::from_secs_f64(settings.connect_seconds),
                client.get(&url).send(),
            ) => sent,
        };
        match sent {
            // 200이면 통과. 404는 헬스 경로가 없는 서버로 보고 통과.
            // 401·503 등 나머지는 준비 중으로 보고 계속 대기.
            Ok(Ok(response)) => match response.status().as_u16() {
                200..=299 | HEALTH_MISSING_STATUS => return Ok(()),
                HEALTH_BUSY_STATUS => {}
                _ => {}
            },
            Ok(Err(_)) => {}
            Err(_) => {}
        }
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        if left.is_zero() {
            return Err(HealthError::Timeout {
                seconds: settings.health_wait_seconds,
            });
        }
        let nap = left.min(poll);
        tokio::select! {
            () = cancel.cancelled() => return Err(HealthError::Cancelled),
            () = tokio::time::sleep(nap) => {}
        }
    }
}
