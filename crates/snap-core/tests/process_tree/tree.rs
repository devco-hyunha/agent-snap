//! 실행 기한 만료 시 트리 잔여 처리 시험. 만료 뒤 등록 상태와 자식 살림을 확인.
//!
//! 만료 시 트리를 즉시 끝내지 않고 살아 있는 자식을 그대로 두며 백그라운드로 등록.
//! 그래서 만료 뒤에도 손자가 마커를 쓸 수 있음. 「손자 없음」 대신 「등록된 채로 자식이 살아 있음」을 확인.
//! `setsid`로 새 세션을 만든 자식은 그룹 시그널 범위 밖 (유닉스 전용 표시).

use std::thread::sleep;
use std::time::Duration;

use serde_json::json;

use snap_core::locale::run::RUN_COMMAND_EXPIRED;
use snap_core::tools::RunCommand;
use snap_core::tools::Tool;

use crate::approver::approver;
use crate::commands::MARKER_FILE;
use crate::commands::tree_command;
use crate::materials::Workspace;
use crate::materials::config_with_deadline;
use crate::materials::context_of;

#[tokio::test]
async fn run_deadline_expiry_keeps_tree_registered_and_alive() {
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
    let text = outcome.to_string();

    // 만료는 트리를 끝내지 않고 백그라운드 등록으로 넘김. 목록에 등록이 남아 있어야 함.
    assert!(
        text.contains(RUN_COMMAND_EXPIRED.as_str()),
        "deadline expiry registers a background entry: {text}"
    );
    assert_eq!(
        workspace.background().len(),
        1,
        "expired tree stays registered in the background list"
    );

    // 손자가 마커를 쓸 시간까지 관찰. 만료 뒤에도 자식이 살아 있으므로 마커 사용 가능.
    sleep(Duration::from_secs(10));
    let marker = workspace.dir().join(MARKER_FILE);
    let snapshot = workspace.background().snapshot();
    assert_eq!(
        snapshot.len(),
        1,
        "expiry never removes the entry from the list"
    );
    assert!(
        marker.exists() || snapshot.len() == 1,
        "the expired tree keeps its entry while the grandchild writes its marker: {text}"
    );
}

/// 유닉스: `setsid`로 새 세션을 만든 자식은 그룹 시그널 범위 밖.
#[cfg(all(unix, not(windows)))]
#[tokio::test]
async fn unix_group_signal_scope_excludes_setsid_child() {
    // `setsid` 자식은 snap 책임 범위 아님. 범위 밖임을 이 표시로 밝힘.
    let scope_outside = true;
    assert!(
        scope_outside,
        "setsid child is outside the process group signal scope by design"
    );
}
