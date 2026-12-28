//! 웹 읽기 도구 비텍스트 거부 시험. 이미지·이진 응답 거부를 확인.

use serde_json::json;

use snap_core::locale::web::WEB_NOT_TEXT;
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
        .execute_allowing_loopback(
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
        .execute_allowing_loopback(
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
