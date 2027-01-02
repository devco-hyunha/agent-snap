//! 작업 폴더 밖 `working_dir` 거부 시험. 부모 경로와 밖 절대경로 명령을 실행하지 않음.

use serde_json::json;

use snap_core::locale::guard::GUARD_OUTSIDE_WORKING;
use snap_core::tools::RunCommand;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_without_approver;

#[tokio::test]
async fn rejects_parent_working_dir_without_running() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let marker = workspace.dir().join("boundary-parent.txt");
    let command = format!("echo ran > {}", marker.display());

    let outcome = RunCommand
        .execute(&context, &json!({"command": command, "working_dir": ".."}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "parent working_dir is rejected: {outcome}"
    );
    assert!(
        outcome.to_string().contains(GUARD_OUTSIDE_WORKING.as_str()),
        "rejection uses the outside-working locale key: {outcome}"
    );
    assert!(!marker.exists(), "rejected call must not create the marker");
}

#[tokio::test]
async fn rejects_absolute_working_dir_outside_without_running() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let outside = workspace
        .dir()
        .parent()
        .expect("test reads parent folder")
        .join("outside-run-dir");
    std::fs::create_dir_all(&outside).expect("test creates outside folder");
    let marker = outside.join("boundary-absolute.txt");
    let command = format!("echo ran > {}", marker.display());

    let outcome = RunCommand
        .execute(
            &context,
            &json!({
                "command": command,
                "working_dir": outside.display().to_string(),
            }),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "absolute outside working_dir is rejected: {outcome}"
    );
    assert!(
        outcome.to_string().contains(GUARD_OUTSIDE_WORKING.as_str()),
        "rejection uses the outside-working locale key: {outcome}"
    );
    assert!(!marker.exists(), "rejected call must not create the marker");
}
