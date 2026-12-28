//! 웹 읽기 도구 인자 검증 거부 시험. 주소 결손·잘못된 `max_bytes` 확인.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebFetch;

use crate::materials::Workspace;
use crate::materials::config;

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
