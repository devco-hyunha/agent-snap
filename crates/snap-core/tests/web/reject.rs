//! 웹 읽기 도구 거부 시험. 비텍스트 응답·인자 결손을 확인.
//!
//! 웹 도구는 동기 실행이라 도구를 부르는 쪽은 별도 런타임이 없음. 모의 서버는
//! 다른 스레드 런타임에서 띄워야 도구가 자기 런타임으로 다시 부름.

use serde_json::json;

use snap_core::locale::web::WEB_NOT_TEXT;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebFetch;

use crate::context::server_with_sync;
use crate::materials::Workspace;
use crate::materials::config;

/// 이미지 응답은 거부함. 콘텐츠 타입이 텍스트가 아닌 응답.
#[tokio::test]
async fn web_fetch_rejects_image_content() {
    let body: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let server = server_with_sync(body, Some("image/png".into()));
    let url = format!("{}/image", server.base_url());
    let workspace = Workspace::new();
    let tool = WebFetch;

    let outcome = tool
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"url": url}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Failure {
            reason: WEB_NOT_TEXT.to_owned()
        },
        "image response is rejected"
    );
    server.stop();
}

/// 이진 응답(콘텐츠 타입 없음, 본문에 0이 있음)은 거부함.
#[tokio::test]
async fn web_fetch_rejects_binary_without_content_type() {
    let body: Vec<u8> = vec![0u8, 1, 2, 0, 3];
    let server = server_with_sync(body, None);
    let url = format!("{}/bin", server.base_url());
    let workspace = Workspace::new();
    let tool = WebFetch;

    let outcome = tool
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"url": url}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Failure {
            reason: WEB_NOT_TEXT.to_owned()
        },
        "binary body is rejected"
    );
    server.stop();
}

/// 주소가 없으면 인자 결손 거부.
#[tokio::test]
async fn web_fetch_requires_url() {
    let workspace = Workspace::new();
    let tool = WebFetch;

    let outcome = tool
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({}),
        )
        .await;

    match outcome {
        ToolOutcome::Failure { reason } => assert!(
            reason.contains("url"),
            "missing url argument is named: {reason}"
        ),
        other => panic!("unexpected: {other:?}"),
    }
}

/// `max_bytes`가 형식이 틀리면 인자 형식 오류 거부.
#[tokio::test]
async fn web_fetch_rejects_invalid_max_bytes() {
    let workspace = Workspace::new();
    let tool = WebFetch;

    let outcome = tool
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"url": "http://example.com", "max_bytes": -1}),
        )
        .await;

    match outcome {
        ToolOutcome::Failure { reason } => assert!(
            reason.contains("max_bytes"),
            "invalid max_bytes argument is named: {reason}"
        ),
        other => panic!("unexpected: {other:?}"),
    }
}
