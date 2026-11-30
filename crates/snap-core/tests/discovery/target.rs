//! 대상 아닌 경우 시험. 비대상 종류·주소 이미 있음은 발견 실패.

use snap_core::llm::EndpointKind;

use crate::materials::discover_with_default;

/// `llamacpp`·`vllm`·`openai`는 자동 발견 대상이 아님.
#[tokio::test]
async fn non_target_kinds_are_not_discovered() {
    for kind in [
        EndpointKind::Llamacpp,
        EndpointKind::Vllm,
        EndpointKind::Openai,
        EndpointKind::Openrouter,
    ] {
        let outcome = discover_with_default(kind, "", "http://127.0.0.1:11434/v1").await;
        assert!(
            outcome.is_not_found(),
            "kind {kind} is not a discovery target"
        );
    }
}

/// `base_url`이 채워져 있으면 프로브하지 않고 발견 실패. 설정 입력이 정본.
#[tokio::test]
async fn filled_base_url_is_not_probed() {
    for kind in [EndpointKind::Ollama, EndpointKind::Lmstudio] {
        let outcome = discover_with_default(kind, "http://127.0.0.1:9999/v1", "").await;
        assert!(
            outcome.is_not_found(),
            "kind {kind} keeps the configured address"
        );
    }
}
