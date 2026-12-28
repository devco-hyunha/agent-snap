//! 웹 읽기 도구 잘림 표시 시험. 본문이 상한을 넘으면 잘린 뒤 잘림 글자 수를 붙임.

use serde_json::json;

use snap_core::consts::limits::WEB_MAX_BYTES;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebFetch;

use crate::context::server_with_sync;
use crate::materials::Workspace;
use crate::materials::config;

/// 본문이 기본 상한을 넘는 경우. 잘린 본문과 잘림 글자 수를 함께 받음.
#[tokio::test]
async fn web_fetch_marks_truncation_over_limit() {
    let body: Vec<u8> = std::iter::repeat_n(b'a', WEB_MAX_BYTES + 100).collect();
    let server = server_with_sync(body, Some("text/plain".into()));
    let url = format!("{}/long", server.base_url());
    let workspace = Workspace::new();
    let tool = WebFetch;

    let outcome = tool
        .execute_allowing_loopback(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"url": url}),
        )
        .await;

    match outcome {
        ToolOutcome::Truncated {
            content,
            truncated_chars,
        } => {
            assert_eq!(content.len(), WEB_MAX_BYTES, "본문은 상한까지만 남김");
            assert_eq!(truncated_chars, 100, "잘린 글자 수 = 전체 - 상한");
        }
        other => panic!("unexpected: {other:?}"),
    }
    server.stop();
}

/// `max_bytes` 인자가 있으면 그 값으로 자름.
#[tokio::test]
async fn web_fetch_uses_given_max_bytes() {
    let body = b"0123456789abcdefghij".to_vec();
    let server = server_with_sync(body, Some("text/plain".into()));
    let url = format!("{}/small", server.base_url());
    let workspace = Workspace::new();
    let tool = WebFetch;

    let outcome = tool
        .execute_allowing_loopback(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"url": url, "max_bytes": 6}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Truncated {
            content: "012345".to_owned(),
            truncated_chars: 14,
        },
        "max_bytes cuts body to the given limit"
    );
    server.stop();
}
