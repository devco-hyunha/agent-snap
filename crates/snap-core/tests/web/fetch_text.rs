//! 웹 읽기 도구 본문 읽기 시험. 모의 서버가 내려주는 텍스트 본문을 그대로 받는지 확인.

use serde_json::json;

use snap_core::tools::ToolOutcome;
use snap_core::tools::WebFetch;

use crate::context::server_with_sync;
use crate::materials::Workspace;
use crate::materials::config;

/// 텍스트 본문 읽기. 모의 서버가 내려준 본문을 그대로 받음.
#[tokio::test]
async fn web_fetch_returns_text_body() {
    let server = server_with_sync(
        b"hello web".to_vec(),
        Some("text/plain; charset=utf-8".into()),
    );
    let url = format!("{}/page", server.base_url());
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
        ToolOutcome::Success {
            content: "hello web".to_owned()
        },
        "web_fetch returns text body"
    );
    server.stop();
}

/// 본문이 비어 있어도 성공 결과를 받음. 텍스트 본문이라 잘림 없음.
#[tokio::test]
async fn web_fetch_accepts_empty_body() {
    let server = server_with_sync(Vec::new(), Some("text/plain".into()));
    let url = format!("{}/empty", server.base_url());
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
        ToolOutcome::Success {
            content: String::new()
        },
        "empty body returns empty success"
    );
    server.stop();
}
