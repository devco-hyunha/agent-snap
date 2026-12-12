//! 승인 기한 만료 시험. 응답 없이 기한을 넘기면 만료로 처리됨.

use std::time::Duration;

use snap_core::tools::Approval;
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
    let action = command_action(
        "run_command",
        "command-run",
        LONG_COMMAND,
        &workspace.dir().display().to_string(),
    );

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
