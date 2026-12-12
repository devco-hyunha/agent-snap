//! 반복 상한 시험. 상한 도달 표시와 런 시작 리셋.

use snap_core::agent::LoopLimits;
use snap_core::agent::LoopOutcome;
use snap_core::tools::ToolOutcome;

use crate::r#loop::materials::TOOL_CONTENT;
use crate::r#loop::materials::TOOL_NAME;
use crate::r#loop::materials::config;
use crate::r#loop::materials::loop_request;
use crate::r#loop::run::run_with_rounds;
use crate::registry::registry_with;
use crate::response_chunks::content_chunk;
use crate::response_chunks::tool_call_chunk;
use crate::server::MockServer;

/// 상한 도달까지 쓰는 도구 호출 라운드.
fn tool_round(id: &str) -> Vec<String> {
    vec![tool_call_chunk(id, TOOL_NAME, r#"{"path":"a.txt"}"#)]
}

#[tokio::test]
async fn turn_limit_marks_upper_bound_reached() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    );
    let config = config();
    let mut request = loop_request();
    request.limits = LoopLimits {
        max_tool_rounds: 2,
        ..LoopLimits::default()
    };
    let rounds = vec![tool_round("call-1"), tool_round("call-2")];

    let outcome = run_with_rounds(&server, &registry, &config, &request, rounds).await;

    assert!(
        matches!(outcome, LoopOutcome::TurnLimit { .. }),
        "outcome marks the upper bound"
    );
    let LoopOutcome::TurnLimit {
        record,
        switches: _,
    } = outcome
    else {
        return;
    };
    let assistants = record
        .messages()
        .iter()
        .filter(|message| message.role == snap_core::agent::Role::Assistant)
        .count();
    assert_eq!(
        assistants, 2,
        "loop stops after two rounds and keeps the record"
    );
    assert_eq!(
        server.requests().len(),
        2,
        "loop sends exactly max_tool_rounds requests"
    );

    server.stop();
}

#[tokio::test]
async fn loop_stops_before_first_request_when_limit_is_zero() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    );
    let config = config();
    let mut request = loop_request();
    request.limits = LoopLimits {
        max_tool_rounds: 0,
        ..LoopLimits::default()
    };

    let outcome = run_with_rounds(&server, &registry, &config, &request, Vec::new()).await;

    assert!(
        matches!(outcome, LoopOutcome::TurnLimit { .. }),
        "zero limit ends as turn limit without any request"
    );
    assert!(
        server.requests().is_empty(),
        "no request is sent when limit is zero"
    );

    server.stop();
}

#[tokio::test]
async fn loop_answers_within_limit_when_final_answer_arrives() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    );
    let config = config();
    let rounds = vec![tool_round("call-1"), vec![content_chunk("최종 답")]];

    let outcome = run_with_rounds(&server, &registry, &config, &loop_request(), rounds).await;

    assert!(
        matches!(outcome, LoopOutcome::Answered(_)),
        "answer inside limit is normal end"
    );

    server.stop();
}
