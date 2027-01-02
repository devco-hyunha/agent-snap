//! 루프 기록을 채팅 요청 본문으로 조립함.
//! `tools` 배열 형식은 배열을 싣고, 글자 형식은 배열 없이 시스템 끝에 지시문을 붙임.

use crate::agent::format::ToolCallFormat;
use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::agent::text::text_messages;
use crate::agent::tool::tools_spec;
use crate::llm::ChatMessage;
use crate::llm::ChatRequest;
use crate::tools::ToolRegistry;

/// 루프 입력과 기록을 채팅 요청 본문으로 조립함.
pub fn chat_request(
    request: &LoopRequest,
    record: &MessageRecord,
    registry: &ToolRegistry,
    format: ToolCallFormat,
) -> ChatRequest {
    ChatRequest {
        model_id: request.model_id.clone(),
        messages: messages_of(record, registry, format),
        tools: tools_of(registry, format),
        sampling: request.limits.sampling,
        reasoning: request.reasoning,
        extra: request.extra.clone(),
    }
}

/// `tools` 배열 형식은 기록 그대로, 글자 형식은 시스템 끝에 지시문을 붙임.
fn messages_of(
    record: &MessageRecord,
    registry: &ToolRegistry,
    format: ToolCallFormat,
) -> Vec<ChatMessage> {
    if !format.is_text() {
        return record.chat_messages();
    }
    text_messages(record.messages(), registry)
}

/// 글자 형식은 `tools` 배열을 빼고 서버 기본으로 둠.
fn tools_of(registry: &ToolRegistry, format: ToolCallFormat) -> Vec<serde_json::Value> {
    if format.is_text() {
        return Vec::new();
    }
    tools_spec(registry)
}
