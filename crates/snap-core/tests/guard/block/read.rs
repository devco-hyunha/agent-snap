//! 비밀 파일 읽기 거부 시험. 사용자 설정 폴더와 작업 폴더의 `snap.jsonc`·`credentials.jsonc`를 읽지 않는지 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn read_rejects_credentials_file_in_config_folder() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_config_file("credentials.jsonc", r#"{ "api_keys": {} }"#);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(
        &context,
        &json!({"path": workspace.config_dir().join("credentials.jsonc").display().to_string()}),
    ).await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "credentials file is not readable: {outcome}"
    );
}

#[tokio::test]
async fn read_rejects_snap_file_in_working_folder() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("snap.jsonc", "{}");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "snap.jsonc"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "snap config file is not readable: {outcome}"
    );
}

#[tokio::test]
async fn read_rejects_credentials_file_in_working_subfolder() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("nested/credentials.jsonc", r#"{ "api_keys": {} }"#);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "nested/credentials.jsonc"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "credentials file in a subfolder is not readable: {outcome}"
    );
}
