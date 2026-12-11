//! 검색-치환 일치 규칙 시험. 한 번 일치 치환과 0건·다건 거부를 확인함.

use serde_json::json;

use snap_core::tools::EditFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn edit_replaces_single_match() {
    let workspace = Workspace::new();
    workspace.write_file("once.txt", "alpha\nbeta\ngamma");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    EditFile
        .execute(
            &context,
            &json!({"path": "once.txt", "old_string": "beta", "new_string": "BETA"}),
        )
        .await
        .to_string();

    assert_eq!(
        workspace.read_file("once.txt"),
        "alpha\nBETA\ngamma",
        "single match is replaced"
    );
}

#[tokio::test]
async fn edit_zero_match_fails_with_reason() {
    let workspace = Workspace::new();
    workspace.write_file("none.txt", "alpha");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = EditFile
        .execute(
            &context,
            &json!({"path": "none.txt", "old_string": "zzz", "new_string": "x"}),
        )
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test fails on zero match");
    };
    assert!(
        reason.contains("한 번도"),
        "zero match states the reason: {reason}"
    );
    assert_eq!(
        workspace.read_file("none.txt"),
        "alpha",
        "file stays untouched on failure"
    );
}

#[tokio::test]
async fn edit_multiple_match_fails_without_candidate_positions() {
    let workspace = Workspace::new();
    workspace.write_file("twice.txt", "dup\nmiddle\ndup");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = EditFile
        .execute(
            &context,
            &json!({"path": "twice.txt", "old_string": "dup", "new_string": "x"}),
        )
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test fails on multiple match");
    };
    assert!(
        reason.contains("여러 곳"),
        "multiple match states the reason: {reason}"
    );
    assert!(
        !reason.contains("twice.txt"),
        "reason carries no candidate position: {reason}"
    );
    assert_eq!(
        workspace.read_file("twice.txt"),
        "dup\nmiddle\ndup",
        "file stays untouched on failure"
    );
}
