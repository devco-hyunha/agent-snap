//! stdin 책임 시험. 자식 표준 입력이 닫혀 입력 대기 없이 끝남을 확인함.

use std::time::Instant;

use serde_json::json;

use snap_core::tools::RunCommand;
use snap_core::tools::Tool;

use crate::commands::STDIN_READ_COMMAND;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_without_approver;

#[tokio::test]
async fn stdin_read_command_finishes_without_waiting() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let started = Instant::now();

    let outcome = RunCommand
        .execute(&context, &json!({"command": STDIN_READ_COMMAND}))
        .await;

    let elapsed = started.elapsed();
    assert!(
        elapsed.as_secs() < 30,
        "stdin-read command must finish without waiting: {elapsed:?}, outcome={outcome}"
    );
}
