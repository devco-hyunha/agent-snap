//! 웹 검색 백엔드 3종 시험. 설정 비움·셀프호스트 주소·외부 서비스 주소+키를 확인.
//!
//! 웹 도구는 동기 실행이라 도구를 부르는 쪽은 별도 런타임이 없음. 모의 서버는
//! 다른 스레드 런타임에서 띄워야 도구가 자기 런타임으로 다시 부름.

use serde_json::json;

use snap_core::locale::web::WEB_SEARCH_UNAVAILABLE;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebSearch;

use crate::context::server_with_sync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::search_config;

/// 설정 비움: 도구는 목록에 뜨지만 호출하면 사용 불가 안내.
#[tokio::test]
async fn search_without_settings_reports_unavailable() {
    let workspace = Workspace::new();
    let tool = WebSearch::new();

    let outcome = tool
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Failure {
            reason: WEB_SEARCH_UNAVAILABLE.to_owned()
        },
        "empty search settings report unavailable"
    );
}

/// 셀프호스트 주소 있음: 그 주소로 요청이 가고 결과 목록을 받음.
#[tokio::test]
async fn search_with_selfhost_url_reaches_mock_server() {
    let server = server_with_sync(
        br#"{"results":[{"title":"t1","url":"http://one","snippet":"s1"}]}"#.to_vec(),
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
        ToolOutcome::Success {
            content: "타이틀: t1 | 링크: http://one | 요약: s1".to_owned()
        },
        "selfhost backend reaches the configured address"
    );
    let requests = server.server.requests().snapshot();
    assert_eq!(requests.len(), 1, "selfhost sends one request");
    server.stop();
}

/// 외부 서비스 주소+키 있음: 그 주소로 요청이 가고 키가 인증 헤더로 감.
#[tokio::test]
async fn search_with_external_service_url_and_key_sends_auth_header() {
    let server = server_with_sync(
        br#"{"results":[{"title":"t2","url":"http://two","snippet":"s2"}]}"#.to_vec(),
        Some("application/json".into()),
    );
    let url = server.base_url();
    let workspace = Workspace::new();
    let tool = WebSearch::new();
    let config = search_config(&format!(
        "{{\"service_url\":\"{url}\",\"key\":\"secret-key\"}}"
    ));

    let outcome = tool
        .execute(
            &workspace.context(&config, &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "타이틀: t2 | 링크: http://two | 요약: s2".to_owned()
        },
        "external backend reaches the configured address"
    );
    let requests = server.server.requests().snapshot();
    assert_eq!(requests.len(), 1, "external sends one request");
    assert_eq!(
        requests[0].header("authorization"),
        Some("Bearer secret-key"),
        "external backend attaches the key as auth header"
    );
    server.stop();
}

/// 셀프호스트 주소가 있으면 외부 서비스 설정이 있어도 셀프호스트가 우선.
#[tokio::test]
async fn search_prefers_selfhost_over_external() {
    let server = server_with_sync(
        br#"{"results":[{"title":"t3","url":"http://three","snippet":"s3"}]}"#.to_vec(),
        Some("application/json".into()),
    );
    let url = server.base_url();
    let workspace = Workspace::new();
    let tool = WebSearch::new();
    let config = search_config(&format!(
        "{{\"url\":\"{url}\",\"service_url\":\"http://other.invalid\",\"key\":\"k\"}}"
    ));

    let outcome = tool
        .execute(
            &workspace.context(&config, &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "타이틀: t3 | 링크: http://three | 요약: s3".to_owned()
        },
        "selfhost address wins over external settings"
    );
    server.stop();
}
