//! MCP 도구 승인 경로 시험. 쓰기 판정의 승인 게이트 경로,
//! 거부·만료·계획 모드에서의 실행 차단, 승인 통과 시 실행 확인.
//!
//! 승인 판별은 루프의 승인 계약(`run_call`)이 맡으므로 시험도 `run_call` 경로를 씀.
//! 도구는 동기 실행이라 모의 서버 없이 쓰기 판정만 정하는 가짜 도구를 등록.
//! 임시 폴더·설정·컨텍스트 재료는 `materials`가 맡음.

use snap_core::agent::RecordedToolCall;
use snap_core::agent::run_call;
use snap_core::consts::plan_mode::PlanMode;
use snap_core::locale::agent::TOOL_APPROVAL_REJECTED;
use snap_core::tools::AsyncApprover;

use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_with_approver;
use crate::materials::registry_with;
use crate::write_approver::AllowAllAsync;
use crate::write_approver::RejectAllAsync;

/// 천천히 거부하는 승인자. 기한 만료 경로를 확인하는 데 씀.
struct SlowReject;

impl AsyncApprover for SlowReject {
    fn request(
        &self,
        _action: snap_core::tools::ApprovalAction,
    ) -> snap_core::tools::ApprovalFuture<'_> {
        Box::pin(async {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            snap_core::tools::Approval::Rejected
        })
    }
}

/// 승인 통과면 실행이 나감.
#[tokio::test]
async fn approved_write_runs() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AllowAllAsync;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = registry_with(true);

    let text = run_call(
        &RecordedToolCall::new(None, "fake_write", "{}"),
        &registry,
        &context,
    )
    .await;

    assert!(text.contains("ran"), "승인 통과하면 실행 결과: {text}");
}

/// 승인 거부면 실행이 나가지 않음.
#[tokio::test]
async fn rejected_write_does_not_run() {
    let workspace = Workspace::new();
    let config = config();
    let approver = RejectAllAsync;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = registry_with(true);

    let text = run_call(
        &RecordedToolCall::new(None, "fake_write", "{}"),
        &registry,
        &context,
    )
    .await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "거부하면 승인 거부 문구: {text}"
    );
    assert!(!text.contains("ran"), "거부하면 실행 결과가 나오지 않음");
}

/// 쓰기 판정이 거짓이면 승인 거부자와도 실행이 나감(읽기 도구 자동 통과 경로).
#[tokio::test]
async fn non_write_runs_with_rejecting_approver() {
    let workspace = Workspace::new();
    let config = config();
    let approver = RejectAllAsync;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = registry_with(false);

    let text = run_call(
        &RecordedToolCall::new(None, "fake_write", "{}"),
        &registry,
        &context,
    )
    .await;

    assert!(
        text.contains("ran"),
        "쓰기 판정 거짓이면 승인 거부자와도 실행: {text}"
    );
}

/// 기한 1초 설정. 승인자가 2초 기다리면 만료되어 쓰기가 막힘.
#[tokio::test]
async fn expired_approval_blocks_write() {
    let workspace = Workspace::new();
    let config = config();
    let approver = SlowReject;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = registry_with(true);

    let text = run_call(
        &RecordedToolCall::new(None, "fake_write", "{}"),
        &registry,
        &context,
    )
    .await;

    assert!(
        !text.contains("ran"),
        "승인 기한 만료면 실행되지 않음: {text}"
    );
    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "만료도 승인 거부 문구로 막힘: {text}"
    );
}

/// 계획 모드는 승인보다 먼저 봄. 쓰기 도구는 모드에서 거부됨.
#[tokio::test]
async fn plan_mode_blocks_write_before_approval() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AllowAllAsync;
    let context = context_with_approver(&workspace, &config, &approver);
    context.swap_plan_mode(PlanMode::On);
    let registry = registry_with(true);

    let text = run_call(
        &RecordedToolCall::new(None, "fake_write", "{}"),
        &registry,
        &context,
    )
    .await;

    assert!(
        !text.contains("ran"),
        "계획 모드에서는 쓰기 도구가 실행되지 않음: {text}"
    );
}
