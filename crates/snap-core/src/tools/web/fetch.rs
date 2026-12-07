//! 웹 본문 가져오기. 주소를 열어 바이트와 콘텐츠 타입을 받음.
//! 시간 상한은 OpenCode `webfetch` 관례(120초)를 채택.

use std::time::Duration;

use reqwest::Client;
use reqwest::Method;
use reqwest::Response;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::consts::limits::WEB_MAX_BYTES;
use crate::consts::web::WEB_HEADER_WAIT_SECONDS;
use crate::consts::web::WEB_STREAM_IDLE_SECONDS;
use crate::locale::web::WEB_FETCH_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::web::types::FetchedResponse;

/// 헤더 대기 시간. 요청 전체 시간 한도와 같은 값.
fn header_wait() -> Duration {
    Duration::from_secs_f64(WEB_HEADER_WAIT_SECONDS)
}

/// 본문 조각 사이 최대 대기 시간.
fn idle_wait() -> Duration {
    Duration::from_secs_f64(WEB_STREAM_IDLE_SECONDS)
}

/// 주소를 열어 본문과 콘텐츠 타입을 받음. 실패·취소·시간 초과는 거부 결과를 냄.
/// 비텍스트 판정(`is_text_response`)은 호출자가 상한 확인 전에 맡는다.
pub(super) async fn fetch(
    url: &str,
    cancel: &CancellationToken,
) -> Result<FetchedResponse, ToolOutcome> {
    let client = Client::new();
    let sent = tokio::select! {
        () = cancel.cancelled() => return Err(failure(WEB_FETCH_FAILED.to_owned())),
        sent = timeout(header_wait(), client.request(Method::GET, url).send()) => sent,
    };
    let mut response = match sent {
        Ok(Ok(response)) => response,
        Ok(Err(_)) | Err(_) => return Err(failure(WEB_FETCH_FAILED.to_owned())),
    };
    let content_type = content_type_of(&response);
    let bytes = read_capped(&mut response, cancel).await?;
    Ok(FetchedResponse::new(bytes, content_type))
}

/// 응답에서 콘텐츠 타입 헤더 값만 꺼냄. 없거나 읽기 불가면 없음.
fn content_type_of(response: &Response) -> Option<String> {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// 본문 조각을 유휴 한도와 취소 신호와 함께 읽고 상한 바이트까지만 모음.
/// 바이트 상한은 03-3 값(`WEB_MAX_BYTES`)을 그대로 씀.
async fn read_capped(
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
