//! deadline 책임 시험. 승인 기한 만료 거부 기록·실행 기한 만료 백그라운드 표시·취소 시 Cancelled.

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use snap_core::locale::run::RUN_COMMAND_EXPIRED;
use snap_core::tools::Approval;
use snap_core::tools::Tool;
use snap_core::tools::await_approval;
use snap_core::tools::command_action;

use crate::commands::LONG_COMMAND;
use crate::materials::NoReply;
use crate::materials::Workspace;
use crate::materials::config_with_deadlines;
use crate::materials::context_with_approver;

#[tokio::test]
async fn approval_deadline_expiry_is_rejected() {
    let workspace = Workspace::new();
    let config = config_with_deadlines(600, 1);
    let approver = NoReply;
    let context = context_with_approver(&workspace, &config, &approver);
    let action = command_action(LONG_COMMAND, &workspace.dir().display().to_string(), false);

    let approval = await_approval(
        context.async_approver,
        action,
        Duration::from_secs(config.agent.approval_deadline),
        context.cancel.clone(),
    )
    .await;

    assert_eq!(
        approval,
        Approval::Expired,
        "no reply within the approval deadline expires the approval"
    );
    assert!(
        !approval.is_allowed(),
        "expired approval never allows the command to run"
    );
}

#[tokio::test]
async fn missing_approver_is_missing() {
    let approval = await_approval(
        None,
        command_action("echo none", "dir", false),
        Duration::from_secs(300),
        CancellationToken::new(),
    )
    .await;

    assert_eq!(
        approval,
        Approval::Missing,
        "approver-less context does not wait and reports missing"
    );
    assert!(
        !approval.is_allowed(),
        "missing approval never allows the command to run"
    );
}

#[tokio::test]
async fn cancel_during_approval_wait_is_cancelled() {
    let workspace = Workspace::new();
    let config = config_with_deadlines(600, 300);
    let approver = NoReply;
    let context = context_with_approver(&workspace, &config, &approver);
    let cancel = CancellationToken::new();
    cancel.cancel();

    let approval = await_approval(
        context.async_approver,
        command_action(LONG_COMMAND, &workspace.dir().display().to_string(), false),
        Duration::from_secs(config.agent.approval_deadline),
        cancel,
    )
    .await;

    assert_eq!(
        approval,
        Approval::Cancelled,
        "cancel wins over the approval wait"
    );
    assert!(
        !approval.is_allowed(),
        "cancelled approval never allows the command to run"
    );
}

#[test]
fn run_deadline_expiry_shows_background_transition_mark() {
    let workspace = Workspace::new();
    let config = config_with_deadlines(1, 300);
    let approver = crate::materials::AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    let tool = snap_core::tools::RunCommand;

    let outcome = tool.execute(&context, &serde_json::json!({"command": LONG_COMMAND}));
    let text = outcome.to_string();

    assert!(
        text.contains(RUN_COMMAND_EXPIRED),
        "run deadline expiry turns into the background transition mark: {text}"
    );
}
