//! 비밀 파일 쓰기 거부 시험. 파일 도구가 `snap.jsonc`·`credentials.jsonc`를 만들지 않는지 확인함.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn write_rejects_snap_file_in_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": "snap.jsonc", "content": "{}"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "snap config file is not writable: {outcome}"
    );
    assert!(
        !workspace.dir().join("snap.jsonc").exists(),
        "no file is created"
    );
}

#[tokio::test]
async fn write_rejects_credentials_file_in_config_folder() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let target = workspace.config_dir().join("credentials.jsonc");

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": target.display().to_string(), "content": "{}"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "credentials file is not writable: {outcome}"
    );
    assert!(!target.exists(), "no file is created");
}
