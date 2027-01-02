//! 채팅 요청을 OpenAI 호환 본문 객체로 조립(메시지 직렬화는 `body_messages`, 캐싱은 `caching`).

use serde_json::Map;
use serde_json::Value;

use crate::config::types::Sampling;
use crate::consts::request::BODY_MAX_TOKENS_KEY;
use crate::consts::request::BODY_MESSAGES_KEY;
use crate::consts::request::BODY_MODEL_KEY;
use crate::consts::request::BODY_STREAM_KEY;
use crate::consts::request::BODY_TEMPERATURE_KEY;
use crate::consts::request::BODY_TOOLS_KEY;
use crate::consts::request::BODY_TOP_P_KEY;
use crate::llm::client::body_messages::messages_value;
use crate::llm::client::caching::attach_prompt_caching;
use crate::llm::client::kind::EndpointKind;
use crate::llm::client::reasoning::attach_reasoning;
use crate::llm::client::request::ChatRequest;

/// 채팅 요청을 OpenAI 호환 본문 객체로 조립.
pub fn build_body(request: &ChatRequest, kind: EndpointKind) -> Value {
    build_body_with_caching(request, kind, None, None)
}

/// Prompt Caching 옵션을 포함해 채팅 요청 본문 조립.
pub fn build_body_with_caching(
    request: &ChatRequest,
    kind: EndpointKind,
    prompt_caching: Option<bool>,
    cache_key: Option<&str>,
) -> Value {
    let mut body = Map::new();
    body.insert(
        BODY_MODEL_KEY.to_owned(),
        Value::String(request.model_id.clone()),
    );
    body.insert(
        BODY_MESSAGES_KEY.to_owned(),
        messages_value(&request.messages),
    );
    attach_tools(&mut body, &request.tools);
    attach_sampling(&mut body, &request.sampling);
    attach_reasoning(&mut body, kind, request.reasoning);
    attach_prompt_caching(&mut body, kind, prompt_caching, cache_key);
    attach_extra(&mut body, &request.extra);
    body.insert(BODY_STREAM_KEY.to_owned(), Value::Bool(true));
    Value::Object(body)
}

/// 도구 목록이 있을 때만 본문에 추가.
fn attach_tools(body: &mut Map<String, Value>, tools: &[Value]) {
    if !tools.is_empty() {
        body.insert(BODY_TOOLS_KEY.to_owned(), Value::Array(tools.to_vec()));
    }
}

/// 샘플링 값 중 설정된 항목만 본문에 추가.
fn attach_sampling(body: &mut Map<String, Value>, sampling: &Sampling) {
    if let Some(temperature) = sampling.temperature {
        body.insert(BODY_TEMPERATURE_KEY.to_owned(), Value::from(temperature));
    }
    if let Some(top_p) = sampling.top_p {
        body.insert(BODY_TOP_P_KEY.to_owned(), Value::from(top_p));
    }
    if let Some(max_tokens) = sampling.max_tokens {
        body.insert(BODY_MAX_TOKENS_KEY.to_owned(), Value::from(max_tokens));
    }
}

/// 모델 `extra` 원문을 본문에 병합.
fn attach_extra(body: &mut Map<String, Value>, extra: &Option<Map<String, Value>>) {
    if let Some(extra) = extra {
        for (key, value) in extra {
            body.insert(key.clone(), value.clone());
        }
    }
}
