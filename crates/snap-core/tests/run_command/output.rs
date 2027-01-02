//! 출력 책임 시험. 표준 출력·표준 오류 읽기, 종료 코드 표시, 잘림 표시.

use snap_core::consts::search::SEARCH_MAX_OUTPUT_CHARS;
use snap_core::locale::run::RUN_COMMAND_STATUS_MARK;
use snap_core::tools::RunCommand;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::commands::FAILURE_COMMAND;
use crate::commands::LONG_LINE;
use crate::commands::STDERR_COMMAND;
use crate::commands::STDOUT_COMMAND;
use crate::commands::long_output_command;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_without_approver;

#[tokio::test]
async fn captures_stdout_and_exit_code() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = RunCommand;

    let outcome = tool
        .execute(&context, &serde_json::json!({"command": STDOUT_COMMAND}))
        .await;
    let text = outcome.to_string();

    assert!(
        text.contains("stdout-line"),
        "stdout text reaches the result: {text}"
    );
    assert!(
        text.contains(RUN_COMMAND_STATUS_MARK.as_str()),
        "result carries the exit code mark: {text}"
    );
    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "zero exit code is a success result: {text}"
    );
}

#[tokio::test]
async fn captures_stderr() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = RunCommand;

    let outcome = tool
        .execute(&context, &serde_json::json!({"command": STDERR_COMMAND}))
        .await;
    let text = outcome.to_string();

    assert!(
        text.contains("stderr-line"),
        "stderr text reaches the result: {text}"
    );
}

#[tokio::test]
async fn nonzero_exit_code_is_failure() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = RunCommand;

    let outcome = tool
        .execute(&context, &serde_json::json!({"command": FAILURE_COMMAND}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "nonzero exit code is a failure result: {outcome}"
    );
    assert!(
        outcome
            .to_string()
            .contains(RUN_COMMAND_STATUS_MARK.as_str()),
        "failure result carries the exit code mark: {outcome}"
    );
}

#[tokio::test]
async fn long_output_is_truncated() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = RunCommand;
    let lines = (SEARCH_MAX_OUTPUT_CHARS / LONG_LINE.chars().count()) + 20;
    let command = long_output_command(lines);

    let outcome = tool
        .execute(&context, &serde_json::json!({"command": command}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Truncated { .. }),
        "output over the limit is truncated: {outcome}"
    );
}

#[tokio::test]
async fn short_output_is_not_truncated() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = RunCommand;

    let outcome = tool
        .execute(&context, &serde_json::json!({"command": STDOUT_COMMAND}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "short output stays whole: {outcome}"
    );
}

#[tokio::test]
async fn missing_command_is_failure() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let tool = RunCommand;

    let outcome = tool.execute(&context, &serde_json::json!({})).await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "missing command argument is a failure: {outcome}"
    );
}
