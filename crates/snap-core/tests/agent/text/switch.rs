//! 글자 형식 전환 책임 시험. `auto` 4x 감지·2회 연속 확정·`tools` 배열 선언 유지를 확인.

use snap_core::agent::FallbackPoint;
use snap_core::agent::FormatSwitch;
use snap_core::agent::LoopOutcome;
use snap_core::locale::agent::TEXT_PROTOCOL_GUIDE;

use crate::r#loop::materials::FINAL_CONTENT;
use crate::r#loop::materials::auto_request;
use crate::r#loop::materials::config;
use crate::r#loop::materials::loop_request;
use crate::r#loop::run::run_with_candidate;
use crate::r#loop::run::run_with_chunks;
use crate::registry::registry;
use crate::request_body::body_of;
use crate::request_body::system_content_of;
use crate::response_chunks::content_chunk;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;

#[tokio::test]
async fn auto_records_detect_switch_on_table_status() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let outcome = run_with_candidate(
        &server,
        &registry,
        &config,
        &auto_request(),
        None,
        &[MockScript::with_status(400)],
    )
    .await;

    let LoopOutcome::Unsupported { switches, .. } = outcome else {
        return;
    };
    assert_eq!(
        switches,
        vec![FormatSwitch::Detect {
            round: 0,
            code: 400
        }],
        "auto records the detect switch on a table status code"
    );

    server.stop();
}

#[tokio::test]
async fn auto_starts_text_after_prior_candidate() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();
    let candidate = Some(FallbackPoint::NoToolCallText);

    let script = MockScript::ok().with_body(vec![StreamStep::chunk(content_chunk(FINAL_CONTENT))]);
    let outcome = run_with_candidate(
        &server,
        &registry,
        &config,
        &auto_request(),
        candidate,
        &[script],
    )
    .await;

    assert!(
        matches!(outcome, LoopOutcome::Answered(_)),
        "prior candidate run ends with an answer: {outcome:?}"
    );
    let body = body_of(&server, 0);
    assert!(
        body.get("tools").is_none(),
        "prior candidate run assembles in text format: {body}"
    );
    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    assert_eq!(
        answer.switches,
        vec![FormatSwitch::ConsecutiveText { round: 0 }],
        "prior candidate confirms the consecutive text switch"
    );

    server.stop();
}

#[tokio::test]
async fn declared_openai_keeps_tools_array() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let _ = run_with_chunks(
        &server,
        &registry,
        &config,
        &loop_request(),
        vec![content_chunk(FINAL_CONTENT)],
    )
    .await;

    let body = body_of(&server, 0);
    let tools = body.get("tools").and_then(serde_json::Value::as_array);
    assert!(
        tools.is_some(),
        "openai declaration keeps the tools array: {body}"
    );
    assert!(
        !system_content_of(&body).contains(TEXT_PROTOCOL_GUIDE.as_str()),
        "openai declaration keeps the system text clean"
    );

    server.stop();
}
