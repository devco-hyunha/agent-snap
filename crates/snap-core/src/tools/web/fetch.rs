//! 웹 본문 가져오기. 검증된 IP로 고정한 단발 클라이언트로 리다이렉트를 따라 요청함.
//! 응답 헤더·상한 읽기는 `read`, SSRF 검증은 `ssrf` 모듈이 맡음.

use std::time::Duration;

use reqwest::Client;
use reqwest::Method;
use reqwest::header::LOCATION;
use reqwest::redirect::Policy;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::consts::web::WEB_HEADER_WAIT_SECONDS;
use crate::consts::web::WEB_MAX_REDIRECTS;
use crate::locale::web::WEB_FETCH_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::web::read::content_type_of;
use crate::tools::web::read::read_capped;
use crate::tools::web::ssrf::validate_target;
use crate::tools::web::ssrf_types::ValidatedTarget;
use crate::tools::web::types::FetchedResponse;

/// 헤더 대기 시간. 요청 전체 시간 한도와 같은 값.
fn header_wait() -> Duration {
    Duration::from_secs_f64(WEB_HEADER_WAIT_SECONDS)
}

/// 검증된 IP 주소로 고정한 단발 HTTP 클라이언트 생성(DNS 리바인딩 차단).
fn build_pinned_client(target: &ValidatedTarget) -> Result<Client, ToolOutcome> {
    let mut builder = Client::builder().redirect(Policy::none());
    if !target.addrs.is_empty() {
        builder = builder.resolve_to_addrs(&target.host, &target.addrs);
    }
    builder
        .build()
        .map_err(|_| failure(WEB_FETCH_FAILED.to_owned()))
}

/// 정책을 받아 주소를 열고 리다이렉트마다 SSRF 검사와 IP 고정을 다시 수행함.
/// 비텍스트 판정(`is_text_response`)은 호출자가 상한 확인 전에 맡음.
pub(super) async fn fetch_with_policy(
    url: &str,
    cancel: &CancellationToken,
    allow_loopback: bool,
) -> Result<FetchedResponse, ToolOutcome> {
    let mut target = validate_target(url, allow_loopback, header_wait(), cancel).await?;
    for _ in 0..=WEB_MAX_REDIRECTS {
        let client = build_pinned_client(&target)?;
        let sent = tokio::select! {
            () = cancel.cancelled() => return Err(failure(WEB_FETCH_FAILED.to_owned())),
            sent = timeout(header_wait(), client.request(Method::GET, target.url.clone()).send()) => sent,
        };
        let mut response = match sent {
            Ok(Ok(response)) => response,
            Ok(Err(_)) | Err(_) => return Err(failure(WEB_FETCH_FAILED.to_owned())),
        };
        if response.status().is_redirection() {
            let Some(location) = response
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
            else {
                return Err(failure(WEB_FETCH_FAILED.to_owned()));
            };
            let next = target
                .url
                .join(location)
                .map_err(|_| failure(WEB_FETCH_FAILED.to_owned()))?;
            target = validate_target(next.as_str(), allow_loopback, header_wait(), cancel).await?;
            continue;
        }
        let content_type = content_type_of(&response);
        let bytes = read_capped(&mut response, cancel).await?;
        return Ok(FetchedResponse::new(bytes, content_type));
    }
    Err(failure(WEB_FETCH_FAILED.to_owned()))
}
