//! `.git` 경로 쓰기·편집 거부 시험.

use serde_json::json;

use snap_core::locale::guard::GUARD_GIT_WRITE;
use snap_core::tools::EditFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn write_rejects_git_path() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": ".git/config", "content": "본문"}))
        .await;

    let ToolOutcome::Failure { reason } = outcome else {
        panic!("test expects write git rejection");
    };
    assert_eq!(reason, GUARD_GIT_WRITE);
    assert!(
        !workspace.dir().join(".git/config").exists(),
        "git path file must not be created"
    );
}

#[tokio::test]
async fn edit_rejects_git_path() {
    let workspace = Workspace::new();
    workspace.write_file(".git/config", "원문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = EditFile
        .execute(
            &context,
            &json!({"path": ".git/config", "old_string": "원문", "new_string": "바꿈"}),
        )
        .await;

    let ToolOutcome::Failure { reason } = outcome else {
        panic!("test expects edit git rejection");
    };
    assert_eq!(reason, GUARD_GIT_WRITE);
    assert_eq!(workspace.read_file(".git/config"), "원문");
}

#[tokio::test]
async fn write_rejects_git_path_ignore_case() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": ".GIT/config", "content": "본문"}))
        .await;

    let ToolOutcome::Failure { reason } = outcome else {
        panic!("test expects write .GIT rejection");
    };
    assert_eq!(reason, GUARD_GIT_WRITE);
    assert!(
        !workspace.dir().join(".GIT/config").exists(),
        "case variant git path file must not be created"
    );
}

#[tokio::test]
async fn edit_rejects_git_path_ignore_case() {
    let workspace = Workspace::new();
    workspace.write_file(".GIT/config", "원문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = EditFile
        .execute(
            &context,
            &json!({"path": ".GIT/config", "old_string": "원문", "new_string": "바꿈"}),
        )
        .await;

    let ToolOutcome::Failure { reason } = outcome else {
        panic!("test expects edit .GIT rejection");
    };
    assert_eq!(reason, GUARD_GIT_WRITE);
    assert_eq!(workspace.read_file(".GIT/config"), "원문");
}
