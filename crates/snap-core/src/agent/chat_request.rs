//! 루프 기록을 채팅 요청 본문으로 조립하는 자리. 필드 채우기만 담음.

use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::agent::tools_spec::tools_spec;
use crate::llm::ChatRequest;
use crate::tools::ToolRegistry;

/// 루프 입력과 기록을 채팅 요청 본문으로 조립함.
///
/// `reasoning`·`extra`는 03-4 2안·03-8 3안에서 채울 자리라 지금은 없음.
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
