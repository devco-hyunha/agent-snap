//! 작업 폴더 안 `working_dir` 허용 시험. 하위 폴더 명령이 실행됨.

use serde_json::json;

use snap_core::tools::RunCommand;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::commands::STDOUT_COMMAND;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_without_approver;

#[tokio::test]
async fn allows_working_dir_inside_working_folder() {
    let workspace = Workspace::new();
    let config = config();
    let context = context_without_approver(&workspace, &config);
    let nested = workspace.dir().join("nested");
    std::fs::create_dir_all(&nested).expect("test creates nested folder");

    let outcome = RunCommand
        .execute(
            &context,
            &json!({
                "command": STDOUT_COMMAND,
                "working_dir": "nested",
            }),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "nested working_dir inside the folder runs: {outcome}"
    );
    assert!(
        outcome.to_string().contains("stdout-line"),
        "nested working_dir output reaches the result: {outcome}"
    );
}
