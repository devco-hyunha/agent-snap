//! `.env` 계열 쓰기 거부 시험. 파일 도구가 `.env`와 접두 변형을 만들지 않는지 확인함.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn write_rejects_env_file_in_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": ".env", "content": "SECRET=1"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "env file is not writable: {outcome}"
    );
    assert!(!workspace.dir().join(".env").exists(), "no file is created");
}

#[tokio::test]
async fn write_rejects_env_prefix_variant_in_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let target = workspace.dir().join(".env.local");

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": ".env.local", "content": "SECRET=1"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "env prefix variant is not writable: {outcome}"
    );
    assert!(!target.exists(), "no file is created");
}

#[tokio::test]
async fn write_rejects_env_file_in_config_folder() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let target = workspace.config_dir().join(".env.production");

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": target.display().to_string(), "content": "SECRET=1"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "env file in config folder is not writable: {outcome}"
    );
    assert!(!target.exists(), "no file is created");
}
