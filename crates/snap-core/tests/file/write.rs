//! 쓰기 시험. 부모 폴더 생성과 통째로 바꾸기 규칙을 확인.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::WriteFile;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn write_creates_missing_parent_folder() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": "nested/deep/new.txt", "content": "본문"}),
        )
        .await;

    assert_eq!(
        workspace.read_file("nested/deep/new.txt"),
        "본문",
        "write creates the missing parent folders: {outcome}"
    );
}

#[tokio::test]
async fn write_replaces_existing_file_wholly() {
    let workspace = Workspace::new();
    workspace.write_file("keep.txt", "옛날 본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    WriteFile
        .execute(&context, &json!({"path": "keep.txt", "content": "새 본문"}))
        .await
        .to_string();

    assert_eq!(
        workspace.read_file("keep.txt"),
        "새 본문",
        "write replaces the whole file"
    );
}

#[tokio::test]
async fn write_success_notifies_partial_hint() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": "hint.txt", "content": "본문"}))
        .await;

    let shown = outcome.to_string();
    assert!(
        shown.contains("edit_file"),
        "success notice points at edit_file: {shown}"
    );
}

#[tokio::test]
async fn write_without_content_fails_with_argument_name() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": "no-content.txt"}))
        .await;

    let snap_core::tools::ToolOutcome::Failure { reason } = &outcome else {
        panic!("test fails without content");
    };
    assert!(
        reason.contains("content"),
        "failure names the missing argument: {reason}"
    );
    assert!(
        !workspace.dir().join("no-content.txt").exists(),
        "no file is created on failure"
    );
}
