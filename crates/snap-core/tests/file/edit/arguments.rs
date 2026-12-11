//! 인자 결손·빈 값 시험. 빠진 인자와 빈 문자열을 각각의 이유로 거부는지 확인함.

use serde_json::json;

use snap_core::tools::EditFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn edit_missing_old_string_fails_with_argument_name() {
    let workspace = Workspace::new();
    workspace.write_file("args.txt", "alpha");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = EditFile
        .execute(&context, &json!({"path": "args.txt", "new_string": "x"}))
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test fails on missing old_string");
    };
    assert!(
        reason.contains("old_string"),
        "failure names the missing argument: {reason}"
    );
}

#[tokio::test]
async fn edit_empty_old_string_fails_as_empty_value() {
    let workspace = Workspace::new();
    workspace.write_file("empty-old.txt", "alpha");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = EditFile
        .execute(
            &context,
            &json!({"path": "empty-old.txt", "old_string": "", "new_string": "x"}),
        )
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test fails on empty old_string");
    };
    assert!(
        reason.contains("old_string") && reason.contains("비어"),
        "failure names the argument and states the empty value: {reason}"
    );
    assert_eq!(
        workspace.read_file("empty-old.txt"),
        "alpha",
        "file stays untouched on failure"
    );
}
