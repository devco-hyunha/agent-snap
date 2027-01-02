//! 채팅 요청을 OpenAI 호환 본문 객체로 조립함.

use serde_json::Map;
use serde_json::Value;

use crate::config::types::Sampling;
use crate::consts::request::BODY_ARGUMENTS_KEY;
use crate::consts::request::BODY_CONTENT_KEY;
use crate::consts::request::BODY_FUNCTION_KEY;
use crate::consts::request::BODY_FUNCTION_TYPE;
use crate::consts::request::BODY_MAX_TOKENS_KEY;
use crate::consts::request::BODY_MESSAGES_KEY;
use crate::consts::request::BODY_MODEL_KEY;
use crate::consts::request::BODY_NAME_KEY;
use crate::consts::request::BODY_ROLE_KEY;
use crate::consts::request::BODY_STREAM_KEY;
use crate::consts::request::BODY_TEMPERATURE_KEY;
use crate::consts::request::BODY_TOOL_CALL_ID_KEY;
use crate::consts::request::BODY_TOOL_CALLS_KEY;
use crate::consts::request::BODY_TOOLS_KEY;
use crate::consts::request::BODY_TOP_P_KEY;
use crate::consts::request::ID_KEY;
use crate::llm::client::kind::EndpointKind;
use crate::llm::client::reasoning::attach_reasoning;
use crate::llm::client::request::ChatMessage;
use crate::llm::client::request::ChatRequest;
use crate::llm::client::request::ChatToolCall;

/// `content` 배열 항목의 종류 키.
const BODY_TYPE_KEY: &str = "type";

/// `content` 배열 항목의 글자 종류 값.
const BODY_TYPE_TEXT: &str = "text";

/// `content` 배열 글자 항목의 본문 키.
const BODY_TEXT_KEY: &str = "text";

/// 채팅 요청을 OpenAI 호환 본문 객체로 조립함.
/// `tool_choice`·`n`·`stream_options`·`context_window`는 넣지 않음.
pub fn build_body(request: &ChatRequest, kind: EndpointKind) -> Value {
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
    attach_extra(&mut body, &request.extra);
    body.insert(BODY_STREAM_KEY.to_owned(), Value::Bool(true));
    Value::Object(body)
}

/// 메시지를 본문용 배열로 옮김.
fn messages_value(messages: &[ChatMessage]) -> Value {
    let items: Vec<Value> = messages.iter().map(message_value).collect();
    Value::Array(items)
}

/// 메시지 하나를 본문용 객체로 옮김.
/// 첨부 이미지 블록이 있으면 `content`를 배열로 보내고, `tool_calls`·`tool_call_id`를 OpenAI 규격으로 직렬화.
fn message_value(message: &ChatMessage) -> Value {
    let mut object = Map::new();
    object.insert(
        BODY_ROLE_KEY.to_owned(),
        Value::String(message.role.clone()),
    );
    let content = match &message.attachments {
        Some(blocks) => content_value(&message.content, blocks),
        None => Value::String(message.content.clone()),
    };
    object.insert(BODY_CONTENT_KEY.to_owned(), content);
    if let Some(calls) = &message.tool_calls
        && !calls.is_empty()
    {
        let items: Vec<Value> = calls.iter().map(tool_call_value).collect();
        object.insert(BODY_TOOL_CALLS_KEY.to_owned(), Value::Array(items));
    }
    if let Some(call_id) = &message.tool_call_id {
        object.insert(
            BODY_TOOL_CALL_ID_KEY.to_owned(),
            Value::String(call_id.clone()),
        );
    }
    Value::Object(object)
}

/// 도구 호출 하나를 OpenAI `tool_calls` 항목 객체로 변환.
fn tool_call_value(call: &ChatToolCall) -> Value {
    let mut func = Map::new();
    func.insert(BODY_NAME_KEY.to_owned(), Value::String(call.name.clone()));
    func.insert(
        BODY_ARGUMENTS_KEY.to_owned(),
        Value::String(call.arguments.clone()),
    );
    let mut item = Map::new();
    item.insert(ID_KEY.to_owned(), Value::String(call.id.clone()));
    item.insert(
        BODY_TYPE_KEY.to_owned(),
        Value::String(BODY_FUNCTION_TYPE.to_owned()),
    );
    item.insert(BODY_FUNCTION_KEY.to_owned(), Value::Object(func));
    Value::Object(item)
}

/// 글자 본문과 이미지 블록을 OpenAI `content` 배열로 합침. 블록이 배열이 아니면 글자만 보냄.
fn content_value(text: &str, blocks: &Value) -> Value {
    let Value::Array(items) = blocks else {
        return Value::String(text.to_owned());
    };
    if items.is_empty() {
        return Value::String(text.to_owned());
    }
    let mut parts = vec![text_part(text)];
    parts.extend(items.iter().cloned());
    Value::Array(parts)
}

/// `content` 배열의 글자 항목 하나.
fn text_part(text: &str) -> Value {
    let mut part = Map::new();
    part.insert(
        BODY_TYPE_KEY.to_owned(),
        Value::String(BODY_TYPE_TEXT.to_owned()),
    );
    part.insert(BODY_TEXT_KEY.to_owned(), Value::String(text.to_owned()));
    Value::Object(part)
}

/// 도구 목록이 있을 때만 본문에 넣음. 빈 목록은 서버 기본.
fn attach_tools(body: &mut Map<String, Value>, tools: &[Value]) {
    if tools.is_empty() {
        return;
    }
    body.insert(BODY_TOOLS_KEY.to_owned(), Value::Array(tools.to_vec()));
}

/// 샘플링 값 중 있는 항목만 본문에 넣음.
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

/// 모델 `extra` 원문을 본문에 그대로 합침. 예약 키는 설정 검증이 이미 거부.
fn attach_extra(body: &mut Map<String, Value>, extra: &Option<Map<String, Value>>) {
    let Some(extra) = extra else {
        return;
    };
    for (key, value) in extra {
        body.insert(key.clone(), value.clone());
    }
}
