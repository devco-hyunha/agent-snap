//! 비정상 HTTP 상태를 가린 요약과 `Retry-After`로 옮김.
//! 본문은 바이트 상한까지. `Retry-After`는 2차 가리기 뒤에만 씀.

use reqwest::Response;

use crate::consts::status::BODY_MAX_BYTES;
use crate::consts::status::RETRY_AFTER_HEADER;
use crate::llm::client::error::TransportError;
use crate::llm::client::known_secrets::KnownSecrets;
use crate::llm::client::redact::redact_known;
use crate::llm::client::retry_after::RetryAfterHeader;
use crate::llm::redacted::RedactedSummary;
use crate::llm::summary::redact_summary;

use crate::llm::SUMMARY_MAX_CHARS;

/// 응답을 읽어 상태 오류로 만듦. 본문은 어림 가리기 뒤 키·호스트로 한 번 더 가림.
pub(super) async fn status_error(
    response: &mut Response,
    secrets: &KnownSecrets,
) -> TransportError {
    let status = response.status().as_u16();
    let retry_after = retry_after_header(response, secrets);
    let raw = body_text(response).await;
    let summary = redact_known(&redact_summary(&raw), secrets);
    TransportError::status(status, summary, retry_after)
}

/// `Retry-After`를 한 번만 읽어 2차 가리기로 옮김.
fn retry_after_header(response: &Response, secrets: &KnownSecrets) -> Option<RetryAfterHeader> {
    let raw = response.headers().get(RETRY_AFTER_HEADER)?.to_str().ok()?;
    let hidden = redact_known(&RedactedSummary::new(raw.to_owned()), secrets);
    Some(RetryAfterHeader::new(hidden.expose().to_owned()))
}

/// 응답 본문을 상한까지만 읽어 텍스트로 옮김.
async fn body_text(response: &mut Response) -> String {
    let mut bytes: Vec<u8> = Vec::new();
    while bytes.len() < BODY_MAX_BYTES {
        match response.chunk().await {
            Ok(Some(chunk)) => bytes.extend_from_slice(&chunk),
            Ok(None) | Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&bytes);
    text.chars().take(SUMMARY_MAX_CHARS).collect()
}
