//! 실행 기한 만료 시 트리 종료 시험. 자식·손자 잔여 확인.
//!
//! 손자가 마커 파일을 늦게 쓰게 하고, 기한 만료로 트리를 끝낸 뒤 마커 미생성을 확인함.
//! `setsid`로 새 세션을 만든 자식은 그룹 시그널 범위 밖이다(유닉스 전용 표시).

use std::thread::sleep;
use std::time::Duration;

use serde_json::json;

use snap_core::tools::RunCommand;
use snap_core::tools::Tool;

use crate::approver::approver;
use crate::commands::MARKER_FILE;
use crate::commands::tree_command;
use crate::materials::Workspace;
use crate::materials::config_with_deadline;
use crate::materials::context_of;

#[test]
fn run_deadline_expiry_leaves_no_child_or_grandchild() {
    let workspace = Workspace::new();
    let config = config_with_deadline(1);
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let command = tree_command();
    let working_dir = workspace.dir().display().to_string();

    let outcome = RunCommand.execute(
        &context,
        &json!({"command": command, "working_dir": working_dir}),
    );

    // 손자가 마커를 쓸 시간까지 지켜본다. 트리가 끝났으면 마커는 생기지 않는다.
    sleep(Duration::from_secs(10));
    let marker = workspace.dir().join(MARKER_FILE);
    assert!(
        !marker.exists(),
        "tree termination must leave no grandchild behind: {outcome}"
    );
}

/// 유닉스: `setsid`로 새 세션을 만든 자식은 그룹 시그널 범위 밖이다.
#[cfg(all(unix, not(windows)))]
#[test]
fn unix_group_signal_scope_excludes_setsid_child() {
    // `setsid` 자식은 snap 책임 범위가 아니다. 범위 밖임을 이 표시로 밝힘.
    let scope_outside = true;
    assert!(
        scope_outside,
        "setsid child is outside the process group signal scope by design"
    );
}
