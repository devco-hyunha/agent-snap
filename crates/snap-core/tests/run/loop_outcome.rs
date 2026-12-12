//! 단발 실행 루프 출력 시험. 모의 클라이언트로 `LoopOutcome` 4종을 확인.
//! 왕복·상한·미지원·전환 경로는 `tests/agent` 트리가 맡고, 여기서는 주입 경로만 확인.

use std::path::Path;

use snap_core::agent::LoopOutcome;
use snap_core::run::RunInput;
use snap_core::run::run_with_input;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

use crate::materials;
use crate::mocks;
use crate::static_approver::approver;

/// 루프 출력: 최종 답(`Answered`) 경로를 확인.
#[tokio::test]
async fn answered_path_reaches_final_answer() {
    let config = materials::config();
    let registry = materials::registry();
    let client = mocks::MockClient {
        content: "최종 답".to_owned(),
        finish_reason: None,
        completion_tokens: None,
    };
    let request = materials::request();
    let approver = approver();
    let background = BackgroundList::new();
    let context = ToolContext::new(
        Path::new("."),
        Path::new("."),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    let outcome = run_with_input(RunInput {
        request: &request,
        client: &client,
        registry: &registry,
        context,
    })
    .await;

    assert!(
        matches!(outcome, LoopOutcome::Answered(_)),
        "final answer ends as answered: {outcome:?}"
    );
    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    assert_eq!(answer.content, "최종 답", "final answer keeps the content");
}

/// 루프 출력: 최종 답에 종료 이유·생성 토큰 수가 실림.
#[tokio::test]
async fn answered_path_carries_finish_reason_and_tokens() {
    let config = materials::config();
    let registry = materials::registry();
    let client = mocks::MockClient {
        content: "최종 답".to_owned(),
        finish_reason: Some("stop".to_owned()),
        completion_tokens: Some(42),
    };
    let request = materials::request();
    let approver = approver();
    let background = BackgroundList::new();
    let context = ToolContext::new(
        Path::new("."),
        Path::new("."),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    let outcome = run_with_input(RunInput {
        request: &request,
        client: &client,
        registry: &registry,
        context,
    })
    .await;

    let LoopOutcome::Answered(answer) = outcome else {
        return;
    };
    assert_eq!(
        answer.finish_reason.as_deref(),
        Some("stop"),
        "finish reason is read from the last delta"
    );
    assert_eq!(
        answer.tokens_predicted,
        Some(42),
        "completion tokens are read from usage"
    );
}

/// 루프 출력: 반복 상한(`TurnLimit`) 경로를 확인.
#[tokio::test]
async fn turn_limit_path_stops_at_upper_bound() {
    let config = materials::config();
    let registry = materials::registry();
    let client = mocks::MockClient {
        content: "답".to_owned(),
        finish_reason: None,
        completion_tokens: None,
    };
    let mut request = materials::request();
    request.limits.max_tool_rounds = 0;
    let approver = approver();
    let background = BackgroundList::new();
    let context = ToolContext::new(
        Path::new("."),
        Path::new("."),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    let outcome = run_with_input(RunInput {
        request: &request,
        client: &client,
        registry: &registry,
        context,
    })
    .await;

    assert!(
        matches!(outcome, LoopOutcome::TurnLimit { .. }),
        "zero limit ends as turn limit: {outcome:?}"
    );
}

/// 루프 출력: 전송 오류(`Failed`) 경로를 확인.
#[tokio::test]
async fn failed_path_reports_transport_error() {
    let config = materials::config();
    let registry = materials::registry();
    let client = mocks::FailingClient;
    let request = materials::request();
    let approver = approver();
    let background = BackgroundList::new();
    let context = ToolContext::new(
        Path::new("."),
        Path::new("."),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    let outcome = run_with_input(RunInput {
        request: &request,
        client: &client,
        registry: &registry,
        context,
    })
    .await;

    assert!(
        matches!(outcome, LoopOutcome::Failed { .. }),
        "transport error ends as failed: {outcome:?}"
    );
}

/// 루프 출력: 도구 미지원(`Unsupported`) 경로를 확인.
#[tokio::test]
async fn unsupported_path_stops_on_table_code() {
    let config = materials::config();
    let registry = materials::registry();
    let client = mocks::UnsupportedClient;
    let request = materials::request();
    let approver = approver();
    let background = BackgroundList::new();
    let context = ToolContext::new(
        Path::new("."),
        Path::new("."),
        &config,
        &approver,
        CancellationToken::new(),
        &background,
    );

    let outcome = run_with_input(RunInput {
        request: &request,
        client: &client,
        registry: &registry,
        context,
    })
    .await;

    assert!(
        matches!(outcome, LoopOutcome::Unsupported { .. }),
        "tool unsupported ends as unsupported: {outcome:?}"
    );
}
