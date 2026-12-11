//! 명령 중단(루프 취소) 트리거로 트리 전체가 끝나는지 확인함.
//!
//! 손자가 6초 뒤에 마커를 쓰는 명령을 기한보다 먼저 취소하고, 마커 미생성을 확인함.
//! 취소로 트리를 끝내야 손자가 살아남지 않음.

use std::thread::sleep;
use std::time::Duration;

use serde_json::json;
use tokio_util::sync::CancellationToken;

use snap_core::tools::RunCommand;
use snap_core::tools::Tool;

use crate::approver::approver;
use crate::commands::MARKER_FILE;
use crate::commands::tree_command;
use crate::materials::Workspace;
use crate::materials::config_with_deadline;
use crate::materials::context_of_with_cancel;

#[tokio::test]
async fn cancelled_run_leaves_no_child_or_grandchild() {
    let workspace = Workspace::new();
    let config = config_with_deadline(10);
    let approver = approver();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let context = context_of_with_cancel(&workspace, &config, &approver, cancel);
    let command = tree_command();
    let working_dir = workspace.dir().display().to_string();

    let outcome = RunCommand
        .execute(
            &context,
            &json!({"command": command, "working_dir": working_dir}),
        )
        .await;

    // 손자가 마커를 쓸 시간까지 지켜봄. 취소로 트리가 끝났으면 마커는 생기지 않음.
    sleep(Duration::from_secs(10));
    let marker = workspace.dir().join(MARKER_FILE);
    assert!(
        !marker.exists(),
        "cancelling the run must terminate the tree: {outcome}"
    );
}
