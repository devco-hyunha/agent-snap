//! 모의 서버가 받은 요청 본문 단정. `kind`별 강도 칸과 extra·샘플링·모델 칸 확인.

use serde_json::json;
use snap_core::llm::EndpointKind;

use crate::mock::materials::send_and_record;
use crate::script::MockScript;
use crate::server::MockServer;

#[tokio::test]
async fn mock_server_receives_reasoning_effort_for_shared_kinds() {
    let kinds = [
        EndpointKind::Openai,
        EndpointKind::Ollama,
        EndpointKind::Vllm,
        EndpointKind::Llamacpp,
    ];
    for kind in kinds {
        #[allow(clippy::unwrap_used)]
        let server = MockServer::start().await.unwrap();
        server.enqueue(MockScript::ok());

        let recorded = send_and_record(&server, kind, None).await;
        let body: serde_json::Value =
            serde_json::from_str(&recorded.body_text()).expect("recorded body is json");

        assert_eq!(
            body.get("reasoning_effort"),
            Some(&json!("high")),
            "kind {kind} sends flat reasoning_effort"
        );
        assert!(
            body.get("reasoning").is_none(),
            "kind {kind} sends no nested reasoning"
        );

        server.stop();
    }
}

#[tokio::test]
async fn mock_server_receives_nested_reasoning_for_openrouter() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok());

    let recorded = send_and_record(&server, EndpointKind::Openrouter, None).await;
    let body: serde_json::Value =
        serde_json::from_str(&recorded.body_text()).expect("recorded body is json");

    assert_eq!(
        body.get("reasoning"),
        Some(&json!({"effort": "high"})),
        "openrouter nests effort"
    );

    server.stop();
}

#[tokio::test]
async fn mock_server_receives_no_reasoning_for_lmstudio() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok());

    let recorded = send_and_record(&server, EndpointKind::Lmstudio, None).await;
    let body: serde_json::Value =
        serde_json::from_str(&recorded.body_text()).expect("recorded body is json");

    assert!(
        body.get("reasoning_effort").is_none() && body.get("reasoning").is_none(),
        "lmstudio sends no common thinking field"
    );

    server.stop();
}

#[tokio::test]
async fn mock_server_receives_extra_and_stream_and_sampling() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok());

    let recorded = send_and_record(&server, EndpointKind::Openai, None).await;
    let body: serde_json::Value =
        serde_json::from_str(&recorded.body_text()).expect("recorded body is json");

    assert_eq!(body.get("vendor"), Some(&json!("x")), "extra merges as is");
    assert_eq!(body.get("stream"), Some(&json!(true)));
    assert_eq!(body.get("temperature"), Some(&json!(0.5)));
    assert_eq!(body.get("max_tokens"), Some(&json!(64)));
    assert_eq!(body.get("model"), Some(&json!("model-id")));

    server.stop();
}
