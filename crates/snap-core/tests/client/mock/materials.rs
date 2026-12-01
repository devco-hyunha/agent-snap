//! 모의 서버 직접 전송 시험 재료. 요청 골격·전송 창구.
//! 같은 묶음의 본문·헤더·경로 시험이 재사용하는 재료 파일.

use snap_core::config::SecretString;
use snap_core::llm::ChatRequest;
use snap_core::llm::EndpointKind;
use snap_core::llm::ReasoningEffort;
use snap_core::llm::auth_header;
use snap_core::llm::build_body;
use snap_core::llm::completions_url;

use crate::read::RawClient;
use crate::request::materials::request_with_reasoning;
use crate::request::materials::sampling_with_values;
use crate::request::materials::user_message;
use crate::server::MockServer;
use crate::stream::open::base_url;
use serde_json::json;

/// 모의 서버 시험용 요청 골격. 강도·extra·샘플링·메시지를 채움.
fn request() -> ChatRequest {
    let mut request = request_with_reasoning(Some(ReasoningEffort::High));
    request.messages = vec![user_message()];
    request.sampling = sampling_with_values();
    request.extra = Some(extra());
    request
}

/// 시험용 extra. 서버가 받는 그대로 본문에 들어가야 하는 키.
fn extra() -> serde_json::Map<String, serde_json::Value> {
    let mut map = serde_json::Map::new();
    map.insert("vendor".to_owned(), json!("x"));
    map
}

/// 모의 서버에 본문·헤더를 보내고 받은 요청 하나를 꺼냄.
#[allow(clippy::expect_used)]
pub(crate) async fn send_and_record(
    server: &MockServer,
    kind: EndpointKind,
    key: Option<&SecretString>,
) -> crate::types::RecordedRequest {
    let body = build_body(&request(), kind);
    let headers = auth_header(key).into_iter().collect::<Vec<_>>();
    let headers: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let body_text = body.to_string();

    let path = completions_url(&base_url(server))
        .split_once("://")
        .map(|(_, rest)| {
            let slash = rest.find('/').unwrap_or(0);
            rest[slash..].to_owned()
        })
        .unwrap_or_default();

    let mut client = RawClient::connect(server.address())
        .await
        .expect("test connects to mock server");
    let _head = client
        .send("POST", &path, &headers, &body_text)
        .await
        .expect("test sends request");

    server
        .requests()
        .snapshot()
        .into_iter()
        .next()
        .expect("mock server records one request")
}
