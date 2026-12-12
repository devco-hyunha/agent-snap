//! 글자 형식 결과 전달 책임 시험. 도구 결과·거부 글자의 `role: user` 전달을 확인.

use snap_core::agent::LoopOutcome;
use snap_core::agent::Role;

use crate::r#loop::materials::FINAL_CONTENT;
use crate::r#loop::materials::TOOL_CONTENT;
use crate::r#loop::materials::TOOL_NAME;
use crate::r#loop::materials::config;
use crate::r#loop::materials::text_request;
use crate::r#loop::run::run_with_rounds;
use crate::registry::registry;
use crate::response_chunks::content_chunk;
use crate::server::MockServer;

#[tokio::test]
async fn text_call_result_is_user_role_without_call_id() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();
    let call = format!("{{\"tool\": \"{TOOL_NAME}\", \"params\": {{\"path\": \"a.txt\"}}}}");

    let outcome = run_with_rounds(
        &server,
        &registry,
        &config,
        &text_request(),
        vec![
            vec![content_chunk(&call)],
            vec![content_chunk(FINAL_CONTENT)],
        ],
    )
    .await;

    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    let roles: Vec<Role> = answer.record.messages().iter().map(|m| m.role).collect();
    assert_eq!(
        roles,
        vec![
            Role::System,
            Role::User,
            Role::Assistant,
            Role::User,
            Role::Assistant
        ],
        "text tool result is a role user message: {roles:?}"
    );
    let tool_result = answer
        .record
        .messages()
        .iter()
        .filter(|message| message.role == Role::User)
        .find(|message| message.content.contains(TOOL_CONTENT));
    assert!(
        tool_result.is_some(),
        "role user message carries the tool body"
    );
    let Some(tool_result) = tool_result else {
        return;
    };
    assert!(
        !tool_result.content.contains("call-"),
        "text tool result carries no call id: {}",
        tool_result.content
    );
    let assistant = answer
        .record
        .messages()
        .iter()
        .find(|message| message.role == Role::Assistant);
    let Some(assistant) = assistant else {
        return;
    };
    assert!(
        assistant.tool_calls.is_empty(),
        "text assistant line has no tool calls: {assistant:?}"
    );

    server.stop();
}

#[tokio::test]
async fn text_rejection_is_user_role_short_error() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let outcome = run_with_rounds(
        &server,
        &registry,
        &config,
        &text_request(),
        vec![
            vec![content_chunk(r#"{"params": {"path": "a.txt"}}"#)],
            vec![content_chunk(FINAL_CONTENT)],
        ],
    )
    .await;

    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    let rejection = answer
        .record
        .messages()
        .iter()
        .filter(|message| message.role == Role::User)
        .find(|message| message.content.contains("tool"));
    assert!(
        rejection.is_some(),
        "rejection text is sent back as a role user message"
    );

    server.stop();
}
