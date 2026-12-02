//! 문구 책임 시험. locale 키 사용 확인, 동작 단위 표시 확인, 거부 사유 문구가 결과에 실림 확인.

use tokio_util::sync::CancellationToken;

use snap_core::agent::run_call;
use snap_core::locale::run::APPROVAL_ACTION_COMMAND;
use snap_core::locale::run::APPROVAL_ACTION_STDIN;
use snap_core::locale::run::APPROVAL_CANCELLED;
use snap_core::locale::run::APPROVAL_EXPIRED;
use snap_core::locale::run::APPROVAL_MISSING;
use snap_core::locale::run::APPROVAL_REJECTED;
use snap_core::locale::run::RUN_COMMAND_EXPIRED;
use snap_core::locale::run::RUN_COMMAND_FAILED;
use snap_core::locale::run::RUN_COMMAND_SCHEMA_COMMAND;
use snap_core::locale::run::RUN_COMMAND_STATUS_MARK;
use snap_core::tools::RunCommand;
use snap_core::tools::Tool;

use crate::materials::AlwaysReject;
use crate::materials::NoReply;
use crate::materials::Workspace;
use crate::materials::command_call;
use crate::materials::command_registry;
use crate::materials::config;
use crate::materials::config_with_deadlines;
use crate::materials::context_with_approver;
use crate::materials::context_with_approver_and_cancel;
use crate::materials::context_without_approver;

#[test]
fn approval_action_description_comes_from_locale_key() {
    let action = snap_core::tools::command_action("echo a", "dir", false);

    assert_eq!(
        action.description, APPROVAL_ACTION_COMMAND,
        "command action description is the locale key"
    );
}

#[test]
fn stdin_action_description_lists_both_units() {
    let action = snap_core::tools::command_action("echo a", "dir", true);

    assert!(
        action.description.contains(APPROVAL_ACTION_COMMAND),
        "stdin action keeps the command unit"
    );
    assert!(
        action.description.contains(APPROVAL_ACTION_STDIN),
        "stdin action adds the stdin unit: {}",
        action.description
    );
}

#[test]
fn approval_outcome_texts_are_not_empty() {
    assert!(!APPROVAL_EXPIRED.is_empty(), "expired text exists");
    assert!(!APPROVAL_MISSING.is_empty(), "missing text exists");
    assert!(!APPROVAL_CANCELLED.is_empty(), "cancelled text exists");
}

#[test]
fn run_command_texts_are_not_empty() {
    assert!(!RUN_COMMAND_EXPIRED.is_empty(), "run expired text exists");
    assert!(!RUN_COMMAND_FAILED.is_empty(), "run failed text exists");
    assert!(!RUN_COMMAND_STATUS_MARK.is_empty(), "status mark exists");
    assert!(
        !RUN_COMMAND_SCHEMA_COMMAND.is_empty(),
        "schema command text exists"
    );
}

#[test]
fn schema_descriptions_use_locale_keys() {
    let schema = RunCommand.schema();
    let properties = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .expect("test schema has properties");

    let command = properties
        .get("command")
        .and_then(|value| value.get("description"))
        .and_then(serde_json::Value::as_str)
        .expect("test schema has command description");

    assert_eq!(
        command, RUN_COMMAND_SCHEMA_COMMAND,
        "schema description is the locale key"
    );
}

#[test]
fn approval_request_shows_command_and_working_dir_verbatim() {
    let command = "echo 한·글자 100% & dir";
    let working_dir = "C:\\Workspace\\agent-snap";

    let action = snap_core::tools::command_action(command, working_dir, false);

    assert_eq!(action.command, command, "command string stays verbatim");
    assert_eq!(
        action.working_dir, working_dir,
        "working directory stays verbatim"
    );
}

#[tokio::test]
async fn rejection_reason_texts_reach_the_model() {
    let workspace = Workspace::new();
    let registry = command_registry();

    let reject_config = config();
    let reject_approver = AlwaysReject;
    let reject_context = context_with_approver(&workspace, &reject_config, &reject_approver);
    let rejected = run_call(
        &command_call("echo reject-mark"),
        &registry,
        &reject_context,
    )
    .await;
    assert!(
        rejected.contains(APPROVAL_REJECTED),
        "rejected call carries the rejection text: {rejected}"
    );

    let expired_config = config_with_deadlines(600, 1);
    let no_reply = NoReply;
    let expired_context = context_with_approver(&workspace, &expired_config, &no_reply);
    let expired = run_call(
        &command_call("echo expired-mark"),
        &registry,
        &expired_context,
    )
    .await;
    assert!(
        expired.contains(APPROVAL_EXPIRED),
        "expired call carries the deadline text: {expired}"
    );

    let missing_config = config();
    let missing_context = context_without_approver(&workspace, &missing_config);
    let missing = run_call(
        &command_call("echo missing-mark"),
        &registry,
        &missing_context,
    )
    .await;
    assert!(
        missing.contains(APPROVAL_MISSING),
        "missing-approver call carries the missing text: {missing}"
    );

    let cancel = CancellationToken::new();
    cancel.cancel();
    let no_reply = NoReply;
    let cancel_config = config_with_deadlines(600, 300);
    let cancel_context =
        context_with_approver_and_cancel(&workspace, &cancel_config, &no_reply, cancel);
    let cancelled = run_call(
        &command_call("echo cancel-mark"),
        &registry,
        &cancel_context,
    )
    .await;
    assert!(
        cancelled.contains(APPROVAL_CANCELLED),
        "cancelled call carries the cancel text: {cancelled}"
    );
}
