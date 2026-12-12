//! 스트리밍 응답을 열어 헤더까지 받음.
//! reqwest `timeout`·`read_timeout`은 미사용. 본문 읽기와 가리기는 `status`.

use reqwest::Client;
use reqwest::Method;
use reqwest::Response;
use serde_json::Value;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::config::secret_string::SecretString;
use crate::llm::TransportError;
use crate::llm::client::auth::auth_header;
use crate::llm::client::connect::connect_error;
use crate::llm::client::endpoint::completions_url;
use crate::llm::client::known_secrets::KnownSecrets;
use crate::llm::client::status::status_error;
use crate::llm::client::timings::TransportTimings;

/// 검증 통과한 엔드포인트로 스트리밍 응답을 열어 헤더까지 받음.
/// 헤더 대기 시간 초과와 취소를 같은 자리에서 경합.
pub async fn open_stream(
    base_url: &str,
    key: Option<&SecretString>,
    timings: &TransportTimings,
    body: &Value,
    cancel: &CancellationToken,
    secrets: &KnownSecrets,
) -> Result<Response, TransportError> {
    let client = build_client(timings)?;
    let builder = build_request(&client, base_url, key, body);
    let sent = tokio::select! {
        () = cancel.cancelled() => return Err(TransportError::cancelled()),
        sent = timeout(timings.header_wait, builder.send()) => sent,
    };
    let mut response = match sent {
        Ok(Ok(response)) => response,
        Ok(Err(error)) => {
            return Err(connect_error(&error, timings.connect_seconds()));
        }
        Err(_) => return Err(TransportError::header_wait(timings.header_wait_seconds())),
    };
    if !response.status().is_success() {
        return Err(status_error(&mut response, secrets).await);
    }
    Ok(response)
}

/// 연결 시간만 실은 클라이언트. 요청 전체·읽기 시간 설정은 두지 않음.
pub(super) fn build_client(timings: &TransportTimings) -> Result<Client, TransportError> {
    Client::builder()
        .connect_timeout(timings.connect)
        .build()
        .map_err(|error| connect_error(&error, timings.connect_seconds()))
}

/// 연결 시간만 실은 클라이언트. 헬스 대기 등 다른 경로에서도 씀.
pub fn build_health_client(
    settings: &crate::config::types::HttpSettings,
) -> Result<Client, TransportError> {
    Client::builder()
        .connect_timeout(std::time::Duration::from_secs_f64(settings.connect_seconds))
        .build()
        .map_err(|error| connect_error(&error, settings.connect_seconds))
}

/// 스트리밍 채팅 요청 조립. 인증 헤더는 키가 있을 때만.
fn build_request(
    client: &Client,
    base_url: &str,
    key: Option<&SecretString>,
    body: &Value,
) -> reqwest::RequestBuilder {
    let mut builder = client.request(Method::POST, completions_url(base_url));
    if let Some((name, value)) = auth_header(key) {
        builder = builder.header(name, value);
    }
    builder.json(body)
}
