//! 모의 서버가 받은 헤더·경로 단정. 키가 헤더로만 가고 본문·경로에 남지 않음 확인.

use snap_core::config::SecretString;
use snap_core::llm::EndpointKind;

use crate::mock::materials::send_and_record;
use crate::request::materials::KEY;
use crate::script::MockScript;
use crate::server::MockServer;

#[tokio::test]
async fn mock_server_receives_bearer_header_only_for_key() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok());

    let key = SecretString::new(KEY.to_owned());
    let recorded = send_and_record(&server, EndpointKind::Openai, Some(&key)).await;

    assert_eq!(
        recorded.header("authorization"),
        Some("Bearer sk-testvalue123"),
        "key goes to authorization header only"
    );
    assert!(
        !recorded.body_text().contains(KEY),
        "body carries no key value"
    );
    assert!(!recorded.path.contains(KEY), "path carries no key value");

    server.stop();
}

#[tokio::test]
async fn mock_server_accepts_request_without_authorization_header() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok());

    let recorded = send_and_record(&server, EndpointKind::Ollama, None).await;

    assert!(
        recorded.header("authorization").is_none(),
        "keyless endpoint sends no authorization header"
    );

    server.stop();
}
