//! 채팅 메시지 목록을 OpenAI 호환 JSON 배열로 직렬화.

use serde_json::Map;
use serde_json::Value;

use crate::consts::request::BODY_ARGUMENTS_KEY;
use crate::consts::request::BODY_CONTENT_KEY;
use crate::consts::request::BODY_FUNCTION_KEY;
use crate::consts::request::BODY_FUNCTION_TYPE;
use crate::consts::request::BODY_NAME_KEY;
use crate::consts::request::BODY_ROLE_KEY;
use crate::consts::request::BODY_TOOL_CALL_ID_KEY;
use crate::consts::request::BODY_TOOL_CALLS_KEY;
use crate::consts::request::ID_KEY;
use crate::llm::client::request::ChatMessage;
use crate::llm::client::request::ChatToolCall;

/// `content` 배열 항목의 종류 키.
const BODY_TYPE_KEY: &str = "type";

/// `content` 배열 항목의 글자 종류 값.
const BODY_TYPE_TEXT: &str = "text";

/// `content` 배열 글자 항목의 본문 키.
const BODY_TEXT_KEY: &str = "text";

/// 메시지 목록을 본문용 JSON 배열로 변환.
pub(super) fn messages_value(messages: &[ChatMessage]) -> Value {
    let items: Vec<Value> = messages.iter().map(message_value).collect();
    Value::Array(items)
}

/// 단일 메시지를 본문용 JSON 객체로 변환.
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

/// 글자 본문과 이미지 블록을 OpenAI `content` 배열로 합침.
fn content_value(text: &str, blocks: &Value) -> Value {
    let Value::Array(items) = blocks else {
        return Value::String(text.to_owned());
    };
    if items.is_empty() {
        return Value::String(text.to_owned());
    }
    let mut part = Map::new();
    part.insert(
        BODY_TYPE_KEY.to_owned(),
        Value::String(BODY_TYPE_TEXT.to_owned()),
    );
    part.insert(BODY_TEXT_KEY.to_owned(), Value::String(text.to_owned()));
    let mut parts = vec![Value::Object(part)];
    parts.extend(items.iter().cloned());
    Value::Array(parts)
}
