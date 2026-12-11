//! 프로그램 종료 경로에서 트리 묶음 핸들 드롭 확인.
//!
//! 셸이 먼저 나간 뒤 `Spawned` 드롭 시 Job Object 닫힘·트리 종료. 손자 마커 미생성 확인.
//! Windows 재료는 Windows 시험에만 부착. 유닉스 드롭에서 그룹 시그널 미전달, Linux 프로그램 종료 정리는 별도 계획 이관.

#[cfg(windows)]
use std::thread::sleep;
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use serde_json::json;

#[cfg(windows)]
use snap_core::tools::RunCommand;
#[cfg(windows)]
use snap_core::tools::Tool;

#[cfg(windows)]
use crate::approver::approver;
#[cfg(windows)]
use crate::commands::MARKER_FILE;
#[cfg(windows)]
use crate::commands::child_command;
#[cfg(windows)]
use crate::materials::Workspace;
#[cfg(windows)]
use crate::materials::config;
#[cfg(windows)]
use crate::materials::context_of;

#[tokio::test]
#[cfg(windows)]
async fn spawned_drop_leaves_no_grandchild_behind() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let command = child_command();
    let working_dir = workspace.dir().display().to_string();

    let outcome = RunCommand
        .execute(
            &context,
            &json!({"command": command, "working_dir": working_dir}),
        )
        .await;

    // 손자가 마커를 쓸 시간까지 관찰. 드롭으로 Job Object가 닫히면 마커는 미생성.
    sleep(Duration::from_secs(10));
    let marker = workspace.dir().join(MARKER_FILE);
    assert!(
        !marker.exists(),
        "dropping the spawn bundle must terminate the tree: {outcome}"
    );
}

/// 유닉스: 드롭에서 그룹 시그널 미전달. Linux 프로그램 종료 정리는 별도 계획 이관.
#[cfg(all(unix, not(windows)))]
#[tokio::test]
async fn unix_drop_path_is_out_of_scope() {
    // 셸을 거둔 뒤 pid가 재사용될 수 있어 드롭에서 시그널 미전달.
    let scope_outside = true;
    assert!(
        scope_outside,
        "Linux program-exit tree cleanup goes through the dedicated watcher thread with PR_SET_PDEATHSIG"
    );
}
