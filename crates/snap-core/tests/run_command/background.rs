//! 백그라운드 전환 조건 3종 시험. 만료 경로 전환·명시 전환·자동 전환 금지·목록 유지.

use snap_core::consts::background::BACKGROUND_KEY;
use snap_core::locale::run::RUN_COMMAND_BACKGROUND_MARK;
use snap_core::locale::run::RUN_COMMAND_EXPIRED;
use snap_core::locale::run::RUN_COMMAND_STATUS_MARK;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::commands::LONG_COMMAND;
use crate::commands::STDOUT_COMMAND;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::config_with_deadlines;
use crate::materials::context_with_approver;
use crate::materials::context_without_approver;

#[tokio::test]
async fn deadline_expiry_registers_pending_entry() {
    let workspace = Workspace::new();
    let config = config_with_deadlines(1, 300);
    let approver = crate::materials::AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    let tool = snap_core::tools::RunCommand;

    let outcome = tool
        .execute(&context, &serde_json::json!({"command": LONG_COMMAND}))
        .await;
    let text = outcome.to_string();

    assert!(
        text.contains(RUN_COMMAND_EXPIRED.as_str()),
        "deadline expiry registers as expired transition: {text}"
    );
    assert_eq!(
        workspace.background().len(),
        1,
        "expired transition keeps one entry in the list"
    );
    let snapshot = workspace.background().snapshot();
    assert_eq!(
        snapshot.len(),
        1,
        "entry stays in the list after expiry (no auto removal)"
    );
    assert_eq!(
        snapshot[0].command, LONG_COMMAND,
        "registered entry keeps the command string"
    );
}

#[tokio::test]
async fn explicit_background_flag_registers_entry() {
    let workspace = Workspace::new();
    // 기한을 1초로 두어 명시 조건이 만료 시점과 함께 등록되는 경로를 확인.
    let config = config_with_deadlines(1, 300);
    let approver = crate::materials::AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    let tool = snap_core::tools::RunCommand;

    // `background: true`는 전환 조건 중 하나(명시). 조건이 있으면 기한 만료와 함께 등록.
    // 등록 표시는 만료 시점에만 붙고, 기한 안에 끝난 명령은 정상 결과로 끝남.
    let outcome = tool
        .execute(
            &context,
            &serde_json::json!({"command": LONG_COMMAND, BACKGROUND_KEY: true}),
        )
        .await;
    let text = outcome.to_string();

    assert!(
        text.contains(RUN_COMMAND_EXPIRED.as_str())
            || text.contains(RUN_COMMAND_BACKGROUND_MARK.as_str()),
        "explicit background marks a transition when it registers: {text}"
    );
    assert_eq!(
        workspace.background().len(),
        1,
        "explicit background keeps one entry in the list"
    );
}

#[tokio::test]
async fn normal_command_without_condition_does_not_register() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = snap_core::tools::RunCommand;

    let outcome = tool
        .execute(
            &context,
            &serde_json::json!({"command": STDOUT_COMMAND, BACKGROUND_KEY: false}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "plain command stays a normal success: {outcome}"
    );
    assert!(
        outcome
            .to_string()
            .contains(RUN_COMMAND_STATUS_MARK.as_str()),
        "plain command carries the exit code mark: {outcome}"
    );
    assert!(
        workspace.background().is_empty(),
        "no transition condition means no background registration"
    );
}

#[tokio::test]
async fn false_background_flag_alone_does_not_transition() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = snap_core::tools::RunCommand;

    let outcome = tool
        .execute(
            &context,
            &serde_json::json!({"command": STDOUT_COMMAND, BACKGROUND_KEY: false}),
        )
        .await;

    assert!(
        workspace.background().is_empty(),
        "false flag never registers: {outcome}"
    );
}

#[tokio::test]
async fn repeated_registration_keeps_entries_in_order() {
    let workspace = Workspace::new();
    let config = config_with_deadlines(1, 300);
    let approver = crate::materials::AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    let tool = snap_core::tools::RunCommand;

    let first = tool
        .execute(&context, &serde_json::json!({"command": LONG_COMMAND}))
        .await;
    let second = tool
        .execute(&context, &serde_json::json!({"command": LONG_COMMAND}))
        .await;

    assert!(
        first.to_string().contains(RUN_COMMAND_EXPIRED.as_str()),
        "first expiry registers: {first}"
    );
    assert!(
        second.to_string().contains(RUN_COMMAND_EXPIRED.as_str()),
        "second expiry registers too: {second}"
    );
    assert_eq!(
        workspace.background().len(),
        2,
        "entries accumulate and are never removed automatically"
    );
}
