//! 글자 형식 요청 조립 책임 시험. `tools` 배열 제거와 시스템 끝 지시문만 확인.

use snap_core::locale::agent::TEXT_PROTOCOL_GUIDE;
use snap_core::locale::agent::TEXT_PROTOCOL_TOOL_LIMIT_NOTICE;

use crate::r#loop::materials::FINAL_CONTENT;
use crate::r#loop::materials::NORMS;
use crate::r#loop::materials::TOOL_NAME;
use crate::r#loop::materials::config;
use crate::r#loop::materials::text_request;
use crate::r#loop::run::run_with_chunks;
use crate::registry::registry;
use crate::registry::registry_with_count;
use crate::request_body::body_of;
use crate::request_body::system_content_of;
use crate::response_chunks::content_chunk;
use crate::server::MockServer;

#[tokio::test]
async fn text_declaration_drops_tools_array() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let _ = run_with_chunks(
        &server,
        &registry,
        &config,
        &text_request(),
        vec![content_chunk(FINAL_CONTENT)],
    )
    .await;

    let body = body_of(&server, 0);
    assert!(
        body.get("tools").is_none(),
        "text format request body has no tools array: {body}"
    );

    server.stop();
}

#[tokio::test]
async fn text_declaration_appends_schema_guide_to_system() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let _ = run_with_chunks(
        &server,
        &registry,
        &config,
        &text_request(),
        vec![content_chunk(FINAL_CONTENT)],
    )
    .await;

    let system = system_content_of(&body_of(&server, 0));
    assert!(
        system.contains(NORMS),
        "system message keeps the norms text: {system}"
    );
    assert!(
        system.contains(TEXT_PROTOCOL_GUIDE.as_str()) && system.contains("JSON"),
        "system message carries the text guide with the JSON word: {system}"
    );
    assert!(
        system.contains(TOOL_NAME) && system.contains("path"),
        "system message carries the tool name and argument field: {system}"
    );
    assert!(
        system.contains(r#""tool""#) && system.contains(r#""params""#),
        "system message carries the call example keys: {system}"
    );
    assert!(
        !system.contains(TEXT_PROTOCOL_TOOL_LIMIT_NOTICE.as_str()),
        "one registered tool stays under the limit notice: {system}"
    );

    server.stop();
}

#[tokio::test]
async fn text_guide_notices_when_tools_over_limit() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with_count(21);
    let config = config();

    let _ = run_with_chunks(
        &server,
        &registry,
        &config,
        &text_request(),
        vec![content_chunk(FINAL_CONTENT)],
    )
    .await;

    let system = system_content_of(&body_of(&server, 0));
    assert!(
        system.contains(TEXT_PROTOCOL_TOOL_LIMIT_NOTICE.as_str()),
        "21 registered tools carry the over-limit notice: {system}"
    );

    server.stop();
}
