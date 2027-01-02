//! 실행 기한 만료 시험. 백그라운드 전환 표시.

use snap_core::locale::run::RUN_COMMAND_EXPIRED;
use snap_core::tools::Tool;

use crate::commands::LONG_COMMAND;
use crate::materials::Workspace;
use crate::materials::config_with_deadlines;
use crate::materials::context_with_approver;

#[tokio::test]
async fn run_deadline_expiry_shows_background_transition_mark() {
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
        "run deadline expiry turns into the background transition mark: {text}"
    );
}
