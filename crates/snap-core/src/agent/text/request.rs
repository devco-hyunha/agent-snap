//! 글자 형식 요청 조립. `tools` 배열 없이 시스템 프롬프트 끝에 도구 스키마 글자를 붙임.
//! 형식 상태는 `agent/format`, 글자 형식 파일은 `agent/text`에 묶음.

use crate::agent::types::RecordedMessage;
use crate::agent::types::Role;
use crate::consts::agent::TEXT_PROTOCOL_TOOL_GUIDE_LIMIT;
use crate::llm::ChatMessage;
use crate::locale::agent::TEXT_PROTOCOL_EXAMPLE_MARK;
use crate::locale::agent::TEXT_PROTOCOL_GUIDE;
use crate::locale::agent::TEXT_PROTOCOL_TOOL_LIMIT_NOTICE;
use crate::tools::Tool;
use crate::tools::ToolRegistry;

/// 글자 형식 요청 메시지 목록. 기록에 쌓은 messages를 그대로 두고 시스템 끝에 지시문만 붙임.
pub fn text_messages(
    record_messages: &[RecordedMessage],
    registry: &ToolRegistry,
) -> Vec<ChatMessage> {
    let guide = guide_text(registry);
    let mut messages: Vec<ChatMessage> = record_messages
        .iter()
        .map(RecordedMessage::chat_message)
        .collect();
    let Some(system) = messages
        .iter_mut()
        .find(|message| message.role == Role::System.as_str())
    else {
        return messages;
    };
    system.content = format!("{}\n\n{guide}", system.content);
    messages
}

/// 도구 이름·설명·인자 필드·호출 예시 JSON을 묶은 지시문 글자.
fn guide_text(registry: &ToolRegistry) -> String {
    let schema_lines: String = registry
        .tools()
        .iter()
        .map(|tool| schema_line(tool.as_ref()))
        .collect::<Vec<String>>()
        .join("\n");
    let example = example_line(registry);
    let notice = guide_notice(registry);
    format!(
        "{TEXT_PROTOCOL_GUIDE}\n{schema_lines}\n{TEXT_PROTOCOL_EXAMPLE_MARK}\n{example}\n{notice}"
    )
}

/// 도구 하나분의 스키마 글자 한 줄. 이름·설명·인자 필드.
fn schema_line(tool: &dyn Tool) -> String {
    let fields = schema_fields(tool);
    format!("{} - {} - {}", tool.name(), tool.description(), fields)
}

/// 인자 필드 이름 목록. `properties` 키 이름만 봄.
fn schema_fields(tool: &dyn Tool) -> String {
    tool.schema()
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .map(|fields| fields.keys().cloned().collect::<Vec<String>>().join(", "))
        .unwrap_or_default()
}

/// 호출 예시 JSON 글자. 첫 등록 도구의 이름·첫 인자 필드를 본보기로 씀.
fn example_line(registry: &ToolRegistry) -> String {
    let name = registry
        .tools()
        .first()
        .map(|tool| tool.name().to_owned())
        .unwrap_or_default();
    let field = registry
        .tools()
        .first()
        .map(|tool| {
            tool.schema()
                .get("properties")
                .and_then(serde_json::Value::as_object)
                .and_then(|fields| fields.keys().next().cloned())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    format!("{{\"tool\": \"{name}\", \"params\": {{\"{field}\": \"value\"}}}}")
}

/// 등록 도구 상한 안내. 상한 이하이면 빈 글자.
fn guide_notice(registry: &ToolRegistry) -> &'static str {
    let is_over = registry.len() > TEXT_PROTOCOL_TOOL_GUIDE_LIMIT;
    if is_over {
        return TEXT_PROTOCOL_TOOL_LIMIT_NOTICE.as_str();
    }
    ""
}
