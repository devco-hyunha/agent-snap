//! `.env` 계열 읽기 거부 시험. `.env`와 접두 변형을 읽지 않는지 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[test]
fn read_rejects_env_file_in_working_folder() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file(".env", "SECRET=1");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": ".env"}));

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "env file is not readable: {outcome}"
    );
}

#[test]
fn read_rejects_env_prefix_variant_in_working_folder() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file(".env.local", "SECRET=1");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": ".env.local"}));

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "env prefix variant is not readable: {outcome}"
    );
}

#[test]
fn read_rejects_env_example_file() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file(".env.example", "SECRET=");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": ".env.example"}));

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "env example file is not readable: {outcome}"
    );
}

#[test]
fn read_rejects_env_file_in_working_subfolder() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("nested/.env.production", "SECRET=1");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": "nested/.env.production"}));

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "env file in a subfolder is not readable: {outcome}"
    );
}
