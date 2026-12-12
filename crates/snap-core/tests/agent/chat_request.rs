//! 요청 본문 조립 책임 시험. `chat_request`가 채우는 `model_id`·`messages`·`tools`·`sampling`만 확인.

use snap_core::agent::LoopLimits;
use snap_core::agent::MessageRecord;
use snap_core::agent::Role;
use snap_core::agent::ToolCallFormat;
use snap_core::agent::chat_request;
use snap_core::config::Sampling;
use snap_core::consts::agent::DEFAULT_AGENT_TEMPERATURE;

use crate::r#loop::materials::MODEL_ID;
use crate::r#loop::materials::NORMS;
use crate::r#loop::materials::TASK;
use crate::r#loop::materials::TOOL_NAME;
use crate::r#loop::materials::loop_request;
use crate::registry::registry;

/// 규범·과제를 쌓은 기록.
fn record() -> MessageRecord {
    let mut record = MessageRecord::new();
    record.start(NORMS, None, TASK);
    record
}

#[test]
fn chat_request_carries_model_id_from_loop_request() {
    let chat = chat_request(
        &loop_request(),
        &record(),
        &registry(),
        ToolCallFormat::Openai,
    );
    assert_eq!(chat.model_id, MODEL_ID, "model id comes from loop request");
}

#[test]
fn chat_request_carries_record_messages_in_order() {
    let chat = chat_request(
        &loop_request(),
        &record(),
        &registry(),
        ToolCallFormat::Openai,
    );
    let roles: Vec<&str> = chat.messages.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(
        roles,
        vec!["system", "user"],
        "messages follow the record order"
    );
    assert_eq!(
        chat.messages[0].content, NORMS,
        "system message carries the norms text"
    );
    assert_eq!(
        chat.messages[1].content, TASK,
        "user message carries the task text"
    );
    let roles_in_record: Vec<Role> = record().messages().iter().map(|m| m.role).collect();
    assert_eq!(
        roles_in_record,
        vec![Role::System, Role::User],
        "record keeps system, user order"
    );
}

#[test]
fn chat_request_carries_registered_tools_spec() {
    let chat = chat_request(
        &loop_request(),
        &record(),
        &registry(),
        ToolCallFormat::Openai,
    );
    assert_eq!(chat.tools.len(), 1, "tools carries one registered tool");
    let function = chat.tools[0].get("function");
    assert!(function.is_some(), "tools entry carries a function object");
    let Some(function) = function else {
        return;
    };
    assert_eq!(
        function.get("name").and_then(serde_json::Value::as_str),
        Some(TOOL_NAME),
        "tools entry carries the registered tool name"
    );
}

#[test]
fn chat_request_carries_sampling_from_limits() {
    let mut request = loop_request();
    request.limits = LoopLimits {
        max_tool_rounds: 3,
        sampling: Sampling {
            temperature: Some(0.5),
            top_p: None,
            max_tokens: Some(64),
        },
    };
    let chat = chat_request(&request, &record(), &registry(), ToolCallFormat::Openai);
    assert_eq!(
        chat.sampling.temperature,
        Some(0.5),
        "sampling temperature follows limits"
    );
    assert_eq!(
        chat.sampling.max_tokens,
        Some(64),
        "sampling max tokens follows limits"
    );
    assert_eq!(chat.sampling.top_p, None, "sampling top_p follows limits");
    assert_eq!(
        LoopLimits::default().sampling.temperature,
        Some(DEFAULT_AGENT_TEMPERATURE),
        "default limits keep temperature 0"
    );
}

#[test]
fn chat_request_leaves_reasoning_and_extra_empty() {
    let chat = chat_request(
        &loop_request(),
        &record(),
        &registry(),
        ToolCallFormat::Openai,
    );
    assert!(
        chat.reasoning.is_none(),
        "reasoning is empty until a later form fills it"
    );
    assert!(
        chat.extra.is_none(),
        "extra is empty until a later form fills it"
    );
}
