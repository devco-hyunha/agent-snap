//! 응답 본문 조각을 유휴 한도와 취소 신호와 함께 읽음.
//! reqwest `read_timeout`은 미사용. 유휴는 tokio로 측정.

use reqwest::Response;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::llm::TransportError;
use crate::llm::client::timings::TransportTimings;
use crate::llm::client::traits::StreamReceiver;

/// 응답 본문을 끝까지 읽어 수신자에 넣음.
/// 유휴는 `stream_idle`, 읽기 실패는 `stream_read`(재시도 대상 아님).
pub async fn read_stream<R: StreamReceiver>(
    response: &mut Response,
    receiver: &mut R,
    timings: &TransportTimings,
    cancel: &CancellationToken,
) -> Result<(), TransportError> {
    loop {
        let piece = tokio::select! {
            () = cancel.cancelled() => return Err(TransportError::cancelled()),
            read = timeout(timings.stream_idle, response.chunk()) => {
                match read {
                    Ok(Ok(Some(bytes))) => Some(bytes),
                    Ok(Ok(None)) => return Ok(()),
                    Ok(Err(_)) => {
                        return Err(TransportError::stream_read(timings.connect_seconds()));
                    }
                    Err(_) => return Err(TransportError::idle(timings.stream_idle_seconds())),
                }
            }
        };
        let Some(bytes) = piece else {
            return Ok(());
        };
        receiver.push(&bytes)?;
    }
}
