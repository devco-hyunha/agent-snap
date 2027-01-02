//! OpenAI `tool_calls`/`tool_call_id` 직렬화 및 `ModelConfig` 전 필드 전달 시험.

use serde_json::Map;
use serde_json::Value;
use snap_core::agent::LoopRequest;
use snap_core::agent::MessageRecord;
use snap_core::agent::RecordedToolCall;
use snap_core::agent::ToolCallFormat;
use snap_core::agent::chat_request;
use snap_core::config::types::Config;
use snap_core::config::types::ModelConfig;
use snap_core::config::types::Sampling;
use snap_core::llm::EndpointKind;
use snap_core::llm::ReasoningEffort;
use snap_core::llm::build_body;
use snap_core::tools::ToolRegistry;

#[test]
fn openai_body_serializes_tool_calls_and_tool_call_id() {
    let mut record = MessageRecord::new();
    let call = RecordedToolCall::new(Some("call_abc".to_owned()), "read_file", r#"{"path":"a"}"#);
    record.push_assistant("", std::slice::from_ref(&call));
    record.push_tool_result(&call, "hello");

    let req = LoopRequest::new("m1", "task", "norms", std::path::Path::new("."));
    let chat = chat_request(&req, &record, &ToolRegistry::new(), ToolCallFormat::Openai);
    let body = build_body(&chat, EndpointKind::Openai);
    let messages = body["messages"].as_array().expect("messages array");

    assert_eq!(messages[0]["role"], "assistant");
    assert_eq!(messages[0]["tool_calls"][0]["id"], "call_abc");
    assert_eq!(messages[0]["tool_calls"][0]["type"], "function");
    assert_eq!(
        messages[0]["tool_calls"][0]["function"]["name"],
        "read_file"
    );
    assert_eq!(
        messages[0]["tool_calls"][0]["function"]["arguments"],
        r#"{"path":"a"}"#
    );

    assert_eq!(messages[1]["role"], "tool");
    assert_eq!(messages[1]["tool_call_id"], "call_abc");
    assert_eq!(messages[1]["content"], "hello");
}

#[test]
fn apply_model_config_populates_all_fields_into_chat_request() {
    let mut extra = Map::new();
    extra.insert("seed".to_owned(), Value::from(42));
    let model = ModelConfig {
        name: "local".to_owned(),
        id: "qwen3-coder".to_owned(),
        context_window: 32768,
        sampling: Some(Sampling {
            temperature: Some(0.25),
            top_p: Some(0.9),
            max_tokens: Some(1024),
        }),
        reasoning: Some("high".to_owned()),
        tool_call_form: ToolCallFormat::Auto,
        max_tool_rounds: Some(12),
        prompt_caching: None,
        input_cost_per_1m: None,
        output_cost_per_1m: None,
        cached_input_cost_per_1m: None,
        extra: Some(extra),
    };
    let config: Config = serde_json::from_str("{}").expect("default config");
    let mut req = LoopRequest::new("", "task", "norms", std::path::Path::new("."));
    req.apply_model_config(&config, &model);

    assert_eq!(req.model_id, "qwen3-coder");
    assert_eq!(req.tool_call_format, ToolCallFormat::Auto);
    assert_eq!(req.limits.max_tool_rounds, 12);
    assert_eq!(req.limits.sampling.temperature, Some(0.25));
    assert_eq!(req.limits.sampling.top_p, Some(0.9));
    assert_eq!(req.limits.sampling.max_tokens, Some(1024));
    assert_eq!(req.reasoning, Some(ReasoningEffort::High));
    assert_eq!(
        req.extra.as_ref().and_then(|m| m.get("seed")),
        Some(&Value::from(42))
    );

    let chat = chat_request(
        &req,
        &MessageRecord::new(),
        &ToolRegistry::new(),
        ToolCallFormat::Openai,
    );
    assert_eq!(chat.reasoning, Some(ReasoningEffort::High));
    assert_eq!(
        chat.extra.as_ref().and_then(|m| m.get("seed")),
        Some(&Value::from(42))
    );
}
