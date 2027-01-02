//! 계획 모드 도구 거부·통과 실행 시험. 가짜 도구·가짜 승인자로 네트워크 없이 점검.

use snap_core::agent::run_call;
use snap_core::consts::plan_mode::PlanMode;
use snap_core::locale::agent::TOOL_APPROVAL_REJECTED;
use snap_core::locale::plan_mode::PLAN_MODE_WRITE_REJECTED;

use crate::materials::AlwaysApprove;
use crate::materials::AlwaysApproveAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_with;
use crate::materials::context_with_async;
use crate::materials::read_call;
use crate::materials::registry;
use crate::materials::write_call;

/// 계획 모드에서 쓰기 도구는 승인자가 있어도 거부됨.
#[tokio::test]
async fn write_tool_is_rejected_in_plan_mode() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_with(
        workspace.dir(),
        workspace.config_dir(),
        &config,
        &AlwaysApprove,
        workspace.background(),
        PlanMode::On,
    );
    let registry = registry();

    let text = run_call(&write_call(), &registry, &context).await;

    assert!(
        text.contains(PLAN_MODE_WRITE_REJECTED.as_str()),
        "write tool reports plan mode rejection: {text}"
    );
    assert!(
        !text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "plan mode rejection is separate from approval rejection: {text}"
    );
}

/// 계획 모드에서 읽기 도구는 통과함.
#[tokio::test]
async fn read_tool_passes_in_plan_mode() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_with(
        workspace.dir(),
        workspace.config_dir(),
        &config,
        &AlwaysApprove,
        workspace.background(),
        PlanMode::On,
    );
    let registry = registry();

    let text = run_call(&read_call(), &registry, &context).await;

    assert!(
        text.contains("read-mark"),
        "read tool output reaches the model in plan mode: {text}"
    );
    assert!(
        !text.contains(PLAN_MODE_WRITE_REJECTED.as_str()),
        "read tool is not rejected in plan mode: {text}"
    );
}

/// 일반 모드에서는 쓰기 도구 실행이 승인 경로를 탐.
#[tokio::test]
async fn write_tool_goes_through_approval_in_normal_mode() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(
        workspace.dir(),
        workspace.config_dir(),
        &config,
        &AlwaysApprove,
        &approver,
        workspace.background(),
        PlanMode::Off,
    );
    let registry = registry();

    let text = run_call(&write_call(), &registry, &context).await;

    assert!(
        text.contains("write-mark"),
        "write tool runs through approval in normal mode: {text}"
    );
    assert!(
        !text.contains(PLAN_MODE_WRITE_REJECTED.as_str()),
        "plan mode rejection does not appear in normal mode: {text}"
    );
}
