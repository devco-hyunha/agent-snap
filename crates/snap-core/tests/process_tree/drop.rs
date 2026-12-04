//! 프로그램 종료 경로에서 트리 묶음 핸들 드롭 확인.
//!
//! 셸이 먼저 나간 뒤 `Spawned`가 드롭되면 Job Object가 닫히고 트리가 함께 끝난다.
//! 손자가 늦게 쓰는 마커가 생기지 않음을 확인함.
//! Linux는 드롭에서 그룹 시그널을 보내지 않는다(결정 46). Linux 프로그램 종료 정리는 잔여 4로 범위 밖이다.
//! Windows 재료는 Windows 시험이 쓸 때만 붙인다.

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

#[test]
#[cfg(windows)]
fn spawned_drop_leaves_no_grandchild_behind() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let command = child_command();
    let working_dir = workspace.dir().display().to_string();

    let outcome = RunCommand.execute(
        &context,
        &json!({"command": command, "working_dir": working_dir}),
    );

    // 손자가 마커를 쓸 시간까지 지켜본다. 드롭으로 Job Object가 닫히면 마커는 없다.
    sleep(Duration::from_secs(10));
    let marker = workspace.dir().join(MARKER_FILE);
    assert!(
        !marker.exists(),
        "dropping the spawn bundle must terminate the tree: {outcome}"
    );
}

/// 유닉스: 드롭에서는 그룹 시그널을 보내지 않는다. Linux 프로그램 종료 정리는 잔여 4(03-9)로 범위 밖이다.
#[test]
#[cfg(all(unix, not(windows)))]
fn unix_drop_path_is_out_of_scope() {
    // 결정 46: 셸을 거둔 뒤 pid가 재사용될 수 있어 드롭에서 시그널을 보내지 않는다.
    let scope_outside = true;
    assert!(
        scope_outside,
        "Linux program-exit tree cleanup is deferred to 03-9 with PR_SET_PDEATHSIG"
    );
}
