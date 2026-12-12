//! `glob` 패턴 일치 시험. 패턴에 걸린 경로만 결과로 주는지 확인함.

use serde_json::json;

use snap_core::tools::GlobPaths;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn glob_returns_matching_relative_paths() {
    let workspace = Workspace::new();
    workspace.write_file("src/main.rs", "본문");
    workspace.write_file("src/notes.txt", "본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GlobPaths
        .execute(&context, &json!({"pattern": "**/*.rs"}))
        .await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test matches pattern");
    };
    assert!(
        content.contains("main.rs") && !content.contains("notes.txt"),
        "only matching paths are listed"
    );
    assert!(content.contains("경로 수: 1"), "path count is stated");
}

#[tokio::test]
async fn glob_answers_failure_for_no_match() {
    let workspace = Workspace::new();
    workspace.write_file("keep.txt", "본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GlobPaths
        .execute(&context, &json!({"pattern": "**/*.rs"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "no match answers failure"
    );
}

#[tokio::test]
async fn glob_answers_failure_for_missing_pattern() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GlobPaths.execute(&context, &json!({})).await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "missing pattern answers failure"
    );
}
