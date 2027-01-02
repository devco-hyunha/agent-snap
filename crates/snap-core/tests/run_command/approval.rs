//! 승인 책임 시험. 미승인 미실행·미주입 즉시 거부·표식 소비·비밀 파일 명령 승인 경유.

use snap_core::agent::run_call;
use snap_core::locale::agent::TOOL_APPROVAL_REJECTED;
use snap_core::locale::run::APPROVAL_ACTION_COMMAND;

use crate::commands::READ_FILE_COMMAND;
use crate::materials::AlwaysApprove;
use crate::materials::AlwaysReject;
use crate::materials::Workspace;
use crate::materials::command_call;
use crate::materials::command_registry;
use crate::materials::config;
use crate::materials::context_with_approver;
use crate::materials::context_without_approver;

#[tokio::test]
async fn unapproved_command_does_not_run() {
    let workspace = Workspace::new();
    let config = config();
    let marker = workspace.dir().join("marker.txt");
    let approver = AlwaysReject;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = command_registry();
    let command = format!("echo text > {}", marker.display());

    let text = run_call(&command_call(&command), &registry, &context).await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "unapproved call reports rejection: {text}"
    );
    assert!(
        !marker.exists(),
        "unapproved command must not create the marker file"
    );
}

#[tokio::test]
async fn approved_command_runs() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = command_registry();

    let text = run_call(&command_call("echo approved-run"), &registry, &context).await;

    assert!(
        text.contains("approved-run"),
        "approved command output reaches the model: {text}"
    );
}

#[tokio::test]
async fn missing_approver_rejects_immediately() {
    let workspace = Workspace::new();
    let config = config();
    let marker = workspace.dir().join("missing-marker.txt");
    let context = context_without_approver(&workspace, &config);
    let registry = command_registry();
    let command = format!("echo text > {}", marker.display());

    let text = run_call(&command_call(&command), &registry, &context).await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "call without approver is rejected: {text}"
    );
    assert!(
        !marker.exists(),
        "call without approver must not create the marker file"
    );
}

#[tokio::test]
async fn approval_mark_consumes_after_one_call() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = command_registry();

    let first = run_call(&command_call("echo first"), &registry, &context).await;
    assert!(first.contains("first"), "first approved call runs: {first}");
    assert!(
        !context.has_approval_mark(),
        "approved call clears the mark when it finishes"
    );

    let second = run_call(&command_call("echo second"), &registry, &context).await;
    assert!(
        second.contains("second"),
        "second call goes through the approver again and runs: {second}"
    );
}

#[tokio::test]
async fn secret_file_read_command_goes_through_approver() {
    let workspace = Workspace::new();
    let config = config();
    std::fs::write(workspace.dir().join(".env"), b"SECRET=value").expect("test writes secret file");
    let approver = AlwaysReject;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = command_registry();

    let text = run_call(&command_call(READ_FILE_COMMAND), &registry, &context).await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "secret file read command is rejected without approval: {text}"
    );
    assert!(
        !text.contains("SECRET=value"),
        "rejected secret file read must not leak the file content: {text}"
    );
}

#[tokio::test]
async fn secret_file_read_command_runs_after_approval() {
    let workspace = Workspace::new();
    let config = config();
    std::fs::write(workspace.dir().join(".env"), b"APPROVED-SECRET=value")
        .expect("test writes secret file");
    let approver = AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = command_registry();

    let text = run_call(&command_call(READ_FILE_COMMAND), &registry, &context).await;

    assert!(
        text.contains("APPROVED-SECRET=value"),
        "approved secret file read runs like any other command: {text}"
    );
}

#[tokio::test]
async fn approval_action_is_command_unit() {
    let workspace = Workspace::new();
    let config = config();
    let approver = crate::materials::RecordingApprover::new();
    let context = context_with_approver(&workspace, &config, &approver);
    let registry = command_registry();

    let _ = run_call(&command_call("echo check-action"), &registry, &context).await;

    let records = approver.records();
    let Some(action) = records.first() else {
        panic!("test expects one approval request");
    };
    assert_eq!(
        action.description, APPROVAL_ACTION_COMMAND,
        "approval request names the action unit, not the tool name"
    );
    assert_eq!(
        action.command, "echo check-action",
        "approval request shows the command string verbatim"
    );
    assert_eq!(
        action.working_dir,
        workspace.dir().display().to_string(),
        "approval request shows the working directory verbatim"
    );
}
