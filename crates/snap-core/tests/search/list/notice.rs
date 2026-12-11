//! `list_dir` 안내 시험. 항목 수·잘린 항목 수·고정 제외 안내를 붙이는지 확인함.

use serde_json::json;

use snap_core::tools::ListDir;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn list_dir_states_item_count_and_excluded_note() {
    let workspace = Workspace::new();
    workspace.write_file("a.txt", "본문");
    workspace.write_file("b.txt", "본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ListDir.execute(&context, &json!({})).await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test lists folder");
    };
    assert!(content.contains("항목 수: 2"), "item count is stated");
    assert!(
        content.contains("표시하지 않은 항목 수: 0"),
        "omitted count is stated"
    );
    assert!(
        content.contains("고정 제외: .git, target"),
        "fixed excluded note is stated"
    );
}

#[tokio::test]
async fn list_dir_answers_failure_for_missing_folder() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ListDir.execute(&context, &json!({"path": "missing"})).await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "missing folder answers failure"
    );
}
