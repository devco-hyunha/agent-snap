//! 웹 검색 호출 상한 시험. 상한(2회)을 코드가 판정하고 초과하면 거부함.

use serde_json::json;

use snap_core::locale::web::WEB_SEARCH_LIMIT_EXCEEDED;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebSearch;

use crate::materials::Workspace;
use crate::materials::config;

/// 상한(2회) 안에서는 거부 문구가 안 나옴. 설정이 없으므로 사용 불가 안내가 나옴.
#[tokio::test]
async fn search_allows_calls_within_limit() {
    let workspace = Workspace::new();
    let tool = WebSearch::new();

    for call in 1..=2 {
        let outcome = tool
            .execute(
                &workspace.context(&config(), &crate::approver::AllowAll),
                &json!({"query": "hello"}),
            )
            .await;
        assert_ne!(
            outcome,
            ToolOutcome::Failure {
                reason: WEB_SEARCH_LIMIT_EXCEEDED.to_owned()
            },
            "call {call} within limit is not rejected by the limit"
        );
    }
}

/// 상한(2회)을 넘으면 코드가 거부하고 이유를 돌려줌. 세 번째 호출부터 거부.
#[tokio::test]
async fn search_rejects_calls_over_limit() {
    let workspace = Workspace::new();
    let tool = WebSearch::new();

    for _ in 1..=2 {
        tool.execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;
    }
    let outcome = tool
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Failure {
            reason: WEB_SEARCH_LIMIT_EXCEEDED.to_owned()
        },
        "third call is rejected by the call limit"
    );
}

/// 상한 판정은 도구 객체 단위. 새 도구는 세션을 새로 시작함.
#[tokio::test]
async fn search_limit_is_per_tool_instance() {
    let workspace = Workspace::new();
    let first = WebSearch::new();
    let second = WebSearch::new();

    for _ in 1..=2 {
        first
            .execute(
                &workspace.context(&config(), &crate::approver::AllowAll),
                &json!({"query": "hello"}),
            )
            .await;
    }
    let over = first
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;
    let fresh = second
        .execute(
            &workspace.context(&config(), &crate::approver::AllowAll),
            &json!({"query": "hello"}),
        )
        .await;

    assert_eq!(
        over,
        ToolOutcome::Failure {
            reason: WEB_SEARCH_LIMIT_EXCEEDED.to_owned()
        },
        "first instance is over the limit"
    );
    assert_ne!(
        fresh,
        ToolOutcome::Failure {
            reason: WEB_SEARCH_LIMIT_EXCEEDED.to_owned()
        },
        "second instance starts fresh"
    );
}
