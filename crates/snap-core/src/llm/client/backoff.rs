//! 백오프 대기를 시간 대기와 취소 토큰의 `select!`(biased)로 잼.

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::llm::TransportError;

/// 백오프 대기를 시간 대기와 취소의 `select!`(biased)로 잼.
/// 취소가 이미 켜져 있으면 대기를 채우지 않음.
pub(super) async fn wait_backoff(
    wait: Duration,
    cancel: &CancellationToken,
) -> Result<(), TransportError> {
    tokio::select! {
        biased;
        () = cancel.cancelled() => Err(TransportError::cancelled()),
        () = tokio::time::sleep(wait) => Ok(()),
    }
}
