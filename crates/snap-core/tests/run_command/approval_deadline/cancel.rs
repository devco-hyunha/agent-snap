//! 승인 대기 중 취소 시험. 정지 신호가 승인 대기에 우선함.

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use snap_core::tools::Approval;
use snap_core::tools::await_approval;
use snap_core::tools::command_action;

use crate::commands::LONG_COMMAND;
use crate::materials::NoReply;
use crate::materials::Workspace;
use crate::materials::config_with_deadlines;
use crate::materials::context_with_approver;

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
        command_action(
            "run_command",
            "command-run",
            LONG_COMMAND,
            &workspace.dir().display().to_string(),
        ),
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
