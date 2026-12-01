//! 전환 후보 기록 시험. 텍스트 응답에서 남기는 전환 후보.

use snap_core::agent::FallbackPoint;
use snap_core::agent::LoopOutcome;
use snap_core::agent::Role;

use crate::r#loop::materials::FINAL_CONTENT;
use crate::r#loop::materials::TOOL_NAME;
use crate::r#loop::materials::config;
use crate::r#loop::materials::loop_request;
use crate::r#loop::run::run_with_chunks;
use crate::r#loop::run::run_with_rounds;
use crate::registry::registry;
use crate::response_chunks::content_chunk;
use crate::response_chunks::tool_call_chunk;
use crate::server::MockServer;

#[tokio::test]
async fn answer_after_tool_round_records_text_fallback_candidate() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();
    let rounds = vec![
        vec![tool_call_chunk("call-1", TOOL_NAME, r#"{"path":"a.txt"}"#)],
        vec![content_chunk(FINAL_CONTENT)],
    ];

    let outcome = run_with_rounds(&server, &registry, &config, &loop_request(), rounds).await;

    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    assert_eq!(
        answer.fallback,
        Some(FallbackPoint::NoToolCallText),
        "text answer after a tool round records the switch candidate"
    );

    server.stop();
}

#[tokio::test]
async fn first_text_answer_without_tool_round_records_candidate() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let outcome = run_with_chunks(
        &server,
        &registry,
        &config,
        &loop_request(),
        vec![content_chunk(FINAL_CONTENT)],
    )
    .await;

    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    assert_eq!(
        answer.fallback,
        Some(FallbackPoint::NoToolCallText),
        "text answer records the switch candidate"
    );
    let roles: Vec<Role> = answer.record.messages().iter().map(|m| m.role).collect();
    assert_eq!(
        roles,
        vec![Role::System, Role::User, Role::Assistant],
        "record keeps the text answer"
    );

    server.stop();
}
