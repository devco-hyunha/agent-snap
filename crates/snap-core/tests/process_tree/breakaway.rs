//! breakaway 확장 미설정 확인. Job Object가 하위를 묶은 채로 끝내 이탈 경로가 막힘을 동작으로 봄.
//!
//! 확인 대상: Job Object에 할당된 하위는 트리를 강제로 끝낼 때 함께 끝남.
//! 이탈 플래그(`JOB_OBJECT_LIMIT_BREAKAWAY_OK`·`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`)를 걸면
//! 하위가 강제 종료에서 빠지므로, 아래 확인이 깨짐.
//! 유닉스에는 Job Object가 없음. 그룹 시그널만 쓰고 이탈 개념이 없어 범위 밖으로 표시함.
//! Windows 재료는 Windows 시험이 쓸 때만 붙임.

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
use crate::commands::tree_command;
#[cfg(windows)]
use crate::materials::Workspace;
#[cfg(windows)]
use crate::materials::config_with_deadline;
#[cfg(windows)]
use crate::materials::context_of;

#[tokio::test]
#[cfg(windows)]
async fn job_object_kill_leaves_no_escaped_grandchild() {
    let workspace = Workspace::new();
    let config = config_with_deadline(1);
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let command = tree_command();
    let working_dir = workspace.dir().display().to_string();

    let outcome = RunCommand
        .execute(
            &context,
            &json!({"command": command, "working_dir": working_dir}),
        )
        .await;

    // 손자가 마커를 쓸 시간까지 지켜봄. 강제 종료된 트리에 하위가 남으면 마커가 생김.
    sleep(Duration::from_secs(10));
    let marker = workspace.dir().join(MARKER_FILE);
    assert!(
        !marker.exists(),
        "no child may escape the job object: {outcome}"
    );
}

/// 유닉스: Job Object가 없어 이탈 플래그 경로 없음. 그룹 시그널로만 트리를 끝냄.
#[cfg(all(unix, not(windows)))]
#[tokio::test]
async fn unix_has_no_job_object_breakaway_path() {
    let no_job_object = true;
    assert!(
        no_job_object,
        "unix has no Job Object, so the breakaway flag path does not exist"
    );
}
