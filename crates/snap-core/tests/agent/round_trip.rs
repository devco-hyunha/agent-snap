//! 루프 왕복 시험. 도구 호출 → 결과 → 최종 답 순서.

use snap_core::agent::LoopOutcome;
use snap_core::agent::Role;
use snap_core::tools::ToolOutcome;

use crate::r#loop::materials::FINAL_CONTENT;
use crate::r#loop::materials::TOOL_CONTENT;
use crate::r#loop::materials::TOOL_NAME;
use crate::r#loop::materials::config;
use crate::r#loop::materials::loop_request;
use crate::r#loop::run::run_with_chunks;
use crate::r#loop::run::run_with_rounds;
use crate::registry::registry_with;
use crate::request_body::body_of;
use crate::response_chunks::content_chunk;
use crate::response_chunks::tool_call_chunk;
use crate::server::MockServer;

#[tokio::test]
async fn loop_runs_tool_call_then_final_answer() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    );
    let config = config();
    let rounds = vec![
        vec![tool_call_chunk("call-1", TOOL_NAME, r#"{"path":"a.txt"}"#)],
        vec![content_chunk(FINAL_CONTENT)],
    ];

    let outcome = run_with_rounds(&server, &registry, &config, &loop_request(), rounds).await;

    assert!(
        matches!(outcome, LoopOutcome::Answered(_)),
        "outcome is the final answer"
    );
    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    assert_eq!(
        answer.content, FINAL_CONTENT,
        "final answer is last content"
    );

    let roles: Vec<Role> = answer.record.messages().iter().map(|m| m.role).collect();
    assert_eq!(
        roles,
        vec![
            Role::System,
            Role::User,
            Role::Assistant,
            Role::Tool,
            Role::Assistant
        ],
        "record keeps system, user, assistant, tool, assistant order"
    );

    let tool_message = answer
        .record
        .messages()
        .iter()
        .find(|message| message.role == Role::Tool);
    assert!(
        tool_message.is_some(),
        "record keeps one tool result message"
    );
    let Some(tool_message) = tool_message else {
        return;
    };
    assert_eq!(
        tool_message.tool_call_id.as_deref(),
        Some("call-1"),
        "tool result carries the call id in tool_call_id field"
    );
    assert!(
        tool_message.content.contains(TOOL_CONTENT),
        "tool result carries the tool body"
    );

    server.stop();
}

#[tokio::test]
async fn loop_sends_registered_tools_in_request() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    );
    let config = config();
    let chunks = vec![content_chunk(FINAL_CONTENT)];

    let _ = run_with_chunks(&server, &registry, &config, &loop_request(), chunks).await;

    let body = body_of(&server, 0);
    let tools = body.get("tools").and_then(serde_json::Value::as_array);
    assert!(tools.is_some(), "request body carries a tools array");
    let Some(tools) = tools else {
        return;
    };
    assert_eq!(tools.len(), 1, "request carries one registered tool");
    assert_eq!(
        tools[0].get("type").and_then(serde_json::Value::as_str),
        Some("function"),
        "tools entry is function type"
    );
    let function = tools[0].get("function");
    assert!(function.is_some(), "tools entry carries a function object");
    let Some(function) = function else {
        return;
    };
    assert_eq!(
        function.get("name").and_then(serde_json::Value::as_str),
        Some(TOOL_NAME),
        "tools entry carries the tool name"
    );
    assert!(
        function.get("parameters").is_some(),
        "tools entry carries the parameters schema"
    );

    server.stop();
}

#[tokio::test]
async fn loop_keeps_second_round_request_with_tool_result() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    );
    let config = config();
    let chunks = vec![
        tool_call_chunk("call-9", TOOL_NAME, r#"{"path":"b.txt"}"#),
        content_chunk(FINAL_CONTENT),
    ];

    let _ = run_with_chunks(&server, &registry, &config, &loop_request(), chunks).await;

    let body = body_of(&server, 1);
    let messages = body.get("messages").and_then(serde_json::Value::as_array);
    assert!(
        messages.is_some(),
        "second request body carries a messages array"
    );
    let Some(messages) = messages else {
        return;
    };
    let roles: Vec<&str> = messages
        .iter()
        .filter_map(|message| message.get("role").and_then(serde_json::Value::as_str))
        .collect();
    assert_eq!(
        roles,
        vec!["system", "user", "assistant", "tool"],
        "second request carries the tool result in order"
    );

    server.stop();
}
