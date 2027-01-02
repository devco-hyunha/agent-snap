//! 깨진 인자 JSON 복구 시험. 루프가 짧은 오류를 모델에 돌림.

use snap_core::tools::ToolOutcome;

use crate::r#loop::materials::FINAL_CONTENT;
use crate::r#loop::materials::TOOL_CONTENT;
use crate::r#loop::materials::TOOL_NAME;
use crate::r#loop::materials::config;
use crate::r#loop::materials::loop_request;
use crate::r#loop::run::run_with_rounds;
use crate::registry::registry_with;
use crate::request_body::tool_content_of;
use crate::response_chunks::content_chunk;
use crate::response_chunks::tool_call_chunk;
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

    let content = tool_content_of(&server, 1);
    assert!(
        content.is_some(),
        "second request carries one tool result message"
    );
    let Some(content) = content else {
        return;
    };
    assert!(
        content.contains(ARGUMENTS_PARSE_FAILED.as_str()),
        "tool result carries the short parse error"
    );
    assert!(content.contains(TOOL_NAME), "short error names the tool");
    assert_eq!(
        content.lines().count(),
        1,
        "error is one line because tool_call_id is a dedicated field"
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

    let content = tool_content_of(&server, 1);
    assert!(
        content.is_some(),
        "second request carries one tool result message"
    );
    let Some(content) = content else {
        return;
    };
    assert!(
        content.contains(TOOL_CONTENT),
        "recovered arguments run the tool and pass its result"
    );

    server.stop();
}
