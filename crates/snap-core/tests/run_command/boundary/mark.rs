//! 승인 표식 순서 시험. 표식이 있어도 경계 거부가 먼저 일어남.

use serde_json::json;

use snap_core::agent::run_call;
use snap_core::locale::guard::GUARD_OUTSIDE_WORKING;

use crate::materials::AlwaysApprove;
use crate::materials::Workspace;
use crate::materials::command_registry;
use crate::materials::config;
use crate::materials::context_with_approver;

#[tokio::test]
async fn approval_mark_still_hits_boundary_first() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApprove;
    let context = context_with_approver(&workspace, &config, &approver);
    context.set_approval_mark();
    let registry = command_registry();
    let marker = workspace.dir().join("boundary-mark.txt");
    let command = format!("echo ran > {}", marker.display());
    let call = {
        let arguments = json!({
            "command": command,
            "working_dir": ".."
        })
        .to_string();
        snap_core::agent::RecordedToolCall::new(None, "run_command", &arguments)
    };

    let text = run_call(&call, &registry, &context).await;

    assert!(
        text.contains(GUARD_OUTSIDE_WORKING.as_str()),
        "approval mark still leaves boundary rejection: {text}"
    );
    assert!(
        !marker.exists(),
        "boundary rejection must not run the command"
    );
}
