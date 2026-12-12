//! 승인자 미주입 시험. 승인자가 없으면 기다리지 않고 없음으로 보고함.

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use snap_core::tools::Approval;
use snap_core::tools::await_approval;
use snap_core::tools::command_action;

#[tokio::test]
async fn missing_approver_is_missing() {
    let approval = await_approval(
        None,
        command_action("run_command", "command-run", "echo none", "dir"),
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
