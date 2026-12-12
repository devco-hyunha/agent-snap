//! 웹 검색 요청→결과 목록 전달과 잘림 규칙 시험. 모의 서버 응답을 한 줄 요약으로 받음.
//!
//! 웹 도구는 동기 실행이라 도구를 부르는 쪽은 별도 런타임이 없음. 모의 서버는
//! 다른 스레드 런타임에서 띄워야 도구가 자기 런타임으로 다시 부름.

use serde_json::json;

use snap_core::consts::limits::WEB_MAX_BYTES;
use snap_core::locale::web::WEB_SEARCH_NO_RESULTS;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebSearch;

use crate::context::server_with_sync;
use crate::materials::Workspace;
use crate::materials::search_config;

/// 검색 요청→결과 목록 전달: 여러 건을 한 줄 요약 목록으로 받음.
#[tokio::test]
async fn search_returns_result_lines() {
    let body = r#"{"results":[
        {"title":"가","url":"http://a","snippet":"요약가"},
        {"title":"나","url":"http://b","snippet":"요약나"},
        {"no_url":"링크 없는 항목은 건너뜀"}
    ]}"#;
    let server = server_with_sync(body.as_bytes().to_vec(), Some("application/json".into()));
    let url = server.base_url();
    let workspace = Workspace::new();
    let tool = WebSearch::new();
    let config = search_config(&format!("{{\"url\":\"{url}\"}}"));

    let outcome = tool
        .execute(
            &workspace.context(&config, &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "타이틀: 가 | 링크: http://a | 요약: 요약가\n타이틀: 나 | 링크: http://b | 요약: 요약나"
                .to_owned()
        },
        "search results become one-line summaries"
    );
    let requests = server.server.requests().snapshot();
    assert_eq!(requests.len(), 1, "search sends one request");
    let sent = requests[0].body_text();
    assert!(sent.contains("\"q\":\"hello\""), "query is sent: {sent}");
    server.stop();
}

/// 결과 목록이 비어 있으면 결과 없음 안내.
#[tokio::test]
async fn search_reports_no_results() {
    let server = server_with_sync(
        br#"{"results":[]}"#.to_vec(),
        Some("application/json".into()),
    );
    let url = server.base_url();
    let workspace = Workspace::new();
    let tool = WebSearch::new();
    let config = search_config(&format!("{{\"url\":\"{url}\"}}"));

    let outcome = tool
        .execute(
            &workspace.context(&config, &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Failure {
            reason: WEB_SEARCH_NO_RESULTS.to_owned()
        },
        "empty result list reports no results"
    );
    server.stop();
}

/// 결과 목록이 상한을 넘으면 잘린 뒤 잘림 글자 수를 붙임.
/// 요약이 충분히 길어서 한 줄 형식 전체가 상한을 넘는 경우 확인.
#[tokio::test]
async fn search_truncates_over_limit() {
    let long_snippet = "가".repeat(WEB_MAX_BYTES + 20);
    let body =
        format!(r#"{{"results":[{{"title":"t","url":"http://a","snippet":"{long_snippet}"}}]}}"#);
    let server = server_with_sync(body.into_bytes(), Some("application/json".into()));
    let url = server.base_url();
    let workspace = Workspace::new();
    let tool = WebSearch::new();
    let config = search_config(&format!("{{\"url\":\"{url}\"}}"));

    let outcome = tool
        .execute(
            &workspace.context(&config, &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    // 기대 전체 텍스트를 직접 만들어 같은 잘림 창구 결과와 비교.
    // 잘린 글자 수는 원문 전체 - 상한이므로 창구 정본과 자동으로 같음.
    let full_text = format!("타이틀: t | 링크: http://a | 요약: {long_snippet}",);
    let expected = snap_core::tools::truncate_outcome(&full_text, WEB_MAX_BYTES);
    assert!(
        matches!(expected, ToolOutcome::Truncated { .. }),
        "기대 텍스트는 상한을 넘어야 함: {expected}"
    );
    assert_eq!(outcome, expected, "도구 결과와 잘림 창구 결과가 같음");
    server.stop();
}
