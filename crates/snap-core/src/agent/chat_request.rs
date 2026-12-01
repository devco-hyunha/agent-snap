//! 루프 기록을 채팅 요청 본문으로 조립함.

use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::agent::tools_spec::tools_spec;
use crate::llm::ChatRequest;
use crate::tools::ToolRegistry;

/// 루프 입력과 기록을 채팅 요청 본문으로 조립함.
/// `reasoning`·`extra`는 비움.
pub fn chat_request(
    request: &LoopRequest,
    record: &MessageRecord,
    registry: &ToolRegistry,
) -> ChatRequest {
    ChatRequest {
        model_id: request.model_id.clone(),
        messages: record.chat_messages(),
        tools: tools_spec(registry),
        sampling: request.limits.sampling,
        reasoning: None,
        extra: None,
    }
}
