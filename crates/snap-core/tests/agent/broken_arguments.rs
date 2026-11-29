//! 깨진 인자 JSON 복구 책임 시험: 루프가 짧은 오류를 모델에 돌려주는지만 봄.

use snap_core::tools::ToolOutcome;

use crate::loop_materials::FINAL_CONTENT;
use crate::loop_materials::TOOL_CONTENT;
use crate::loop_materials::TOOL_NAME;
use crate::loop_materials::config;
use crate::loop_materials::content_chunk;
use crate::loop_materials::loop_request;
use crate::loop_materials::registry_with;
use crate::loop_materials::run_with_rounds;
use crate::loop_materials::tool_call_chunk;
use crate::server::MockServer;
use snap_core::locale::agent::ARGUMENTS_PARSE_FAILED;

#[tokio::test]
async fn broken_arguments_send_short_error_to_model() {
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
        vec![tool_call_chunk("call-2", TOOL_NAME, "path a.txt")],
        vec![content_chunk(FINAL_CONTENT)],
    ];

    let outcome = run_with_rounds(&server, &registry, &config, &loop_request(), rounds).await;

    assert!(
        matches!(outcome, snap_core::agent::LoopOutcome::Answered(_)),
        "loop keeps going after a broken arguments round"
    );

    let requests = server.requests().snapshot();
    assert!(
        requests.get(1).is_some(),
        "loop sends a second request after the broken round"
    );
    let Some(second) = requests.get(1) else {
        return;
    };
    let body: serde_json::Value =
        serde_json::from_str(&second.body_text()).expect("second body is json");
    let messages = body.get("messages").and_then(serde_json::Value::as_array);
    assert!(
        messages.is_some(),
        "second request body carries a messages array"
    );
    let Some(messages) = messages else {
        return;
    };
    let tool_message = messages
        .iter()
        .filter(|message| message.get("role").and_then(serde_json::Value::as_str) == Some("tool"))
        .filter_map(serde_json::Value::as_object)
        .next();
    assert!(
        tool_message.is_some(),
        "second request carries one tool result message"
    );
    let Some(tool_message) = tool_message else {
        return;
    };
    assert!(
        tool_message
            .get("content")
            .and_then(serde_json::Value::as_str)
            .is_some(),
        "tool result message carries a string content"
    );
    let Some(content) = tool_message
        .get("content")
        .and_then(serde_json::Value::as_str)
    else {
        return;
    };
    assert!(
        content.contains(ARGUMENTS_PARSE_FAILED),
        "tool result carries the short parse error"
    );
    assert!(content.contains(TOOL_NAME), "short error names the tool");
    assert_eq!(
        content.lines().count(),
        2,
        "error is one line besides the id line"
    );

    server.stop();
}

#[tokio::test]
async fn recovered_arguments_run_the_tool() {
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
        vec![tool_call_chunk(
            "call-3",
            TOOL_NAME,
            "```json\n{\"path\":\"a.txt\"}",
        )],
        vec![content_chunk(FINAL_CONTENT)],
    ];

    let _ = run_with_rounds(&server, &registry, &config, &loop_request(), rounds).await;

    let requests = server.requests().snapshot();
    assert!(
        requests.get(1).is_some(),
        "loop sends a second request after the recovered round"
    );
    let Some(second) = requests.get(1) else {
        return;
    };
    let body: serde_json::Value =
        serde_json::from_str(&second.body_text()).expect("second body is json");
    let messages = body.get("messages").and_then(serde_json::Value::as_array);
    assert!(
        messages.is_some(),
        "second request body carries a messages array"
    );
    let Some(messages) = messages else {
        return;
    };
    let tool_message = messages
        .iter()
        .filter_map(serde_json::Value::as_object)
        .find(|message| message.get("role").and_then(serde_json::Value::as_str) == Some("tool"));
    assert!(
        tool_message.is_some(),
        "second request carries one tool result message"
    );
    let Some(tool_message) = tool_message else {
        return;
    };
    assert!(
        tool_message
            .get("content")
            .and_then(serde_json::Value::as_str)
            .is_some(),
        "tool result message carries a string content"
    );
    let Some(content) = tool_message
        .get("content")
        .and_then(serde_json::Value::as_str)
    else {
        return;
    };
    assert!(
        content.contains(TOOL_CONTENT),
        "recovered arguments run the tool and pass its result"
    );

    server.stop();
}
