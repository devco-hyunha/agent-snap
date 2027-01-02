//! 엔드포인트 종류별 보수적 Prompt Caching 요청 필드 매핑.

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::llm::client::kind::EndpointKind;

/// `EndpointKind`별 허용 Prompt Caching 요청 필드만 안전하게 첨부.
/// `ollama`·`vllm`·`lmstudio`에는 400 오류 방지를 위해 확장 필드를 보내지 않음.
pub fn attach_prompt_caching(
    body: &mut Map<String, Value>,
    kind: EndpointKind,
    enabled: Option<bool>,
    cache_key: Option<&str>,
) {
    match (kind, enabled) {
        (EndpointKind::Openai, Some(true)) => {
            if let Some(key) = cache_key.map(str::trim).filter(|s| !s.is_empty()) {
                body.insert("prompt_cache_key".to_owned(), Value::String(key.to_owned()));
            }
        }
        (EndpointKind::Openrouter, Some(true)) => {
            body.insert("cache_control".to_owned(), json!({ "type": "ephemeral" }));
        }
        (EndpointKind::Llamacpp, Some(flag)) => {
            body.insert("cache_prompt".to_owned(), Value::Bool(flag));
        }
        _ => {}
    }
}
