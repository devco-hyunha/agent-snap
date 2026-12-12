//! `..`로 부모를 넘는 경로 거부 시험. 읽기·쓰기 둘 다 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn read_rejects_path_with_parent_component() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("out.txt", "바깥 본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "../out.txt"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "parent path is rejected: {outcome}"
    );
}

#[tokio::test]
async fn write_rejects_path_with_parent_component() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": "../escape.txt", "content": "본문"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "parent path is rejected: {outcome}"
    );
    assert!(
        !workspace.dir().join("../escape.txt").exists(),
        "no file is written outside the working folder"
    );
}
