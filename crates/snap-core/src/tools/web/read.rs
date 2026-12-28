//! 웹 응답 헤더 추출과 상한 바이트 읽기.

use std::time::Duration;

use reqwest::Response;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::consts::limits::WEB_MAX_BYTES;
use crate::consts::web::WEB_STREAM_IDLE_SECONDS;
use crate::locale::web::WEB_FETCH_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;

/// 본문 조각 사이 최대 대기 시간.
fn idle_wait() -> Duration {
    Duration::from_secs_f64(WEB_STREAM_IDLE_SECONDS)
}

/// 응답에서 콘텐츠 타입 헤더 값만 꺼냄. 없거나 읽기 불가면 없음.
pub(super) fn content_type_of(response: &Response) -> Option<String> {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// 본문 조각을 유휴 한도와 취소 신호와 함께 읽고 상한 바이트까지만 모음.
/// 바이트 상한은 `WEB_MAX_BYTES` 값을 그대로 씀.
pub(super) async fn read_capped(
    response: &mut Response,
    cancel: &CancellationToken,
) -> Result<Vec<u8>, ToolOutcome> {
    let mut bytes: Vec<u8> = Vec::new();
    loop {
        if bytes.len() > WEB_MAX_BYTES {
            break;
        }
        let piece = tokio::select! {
            () = cancel.cancelled() => return Err(failure(WEB_FETCH_FAILED.to_owned())),
            read = timeout(idle_wait(), response.chunk()) => read,
        };
        match piece {
            Ok(Ok(Some(chunk))) => bytes.extend_from_slice(&chunk),
            Ok(Ok(None)) => return Ok(bytes),
            Ok(Err(_)) | Err(_) => return Err(failure(WEB_FETCH_FAILED.to_owned())),
        }
    }
    Ok(bytes)
}
