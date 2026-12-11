//! 차단 안내 문구 시험. 거부 안내에 경로 표시가 실리지 않는지 확인함.

use serde_json::json;

use snap_core::locale::guard::GUARD_OUTSIDE_WORKING;
use snap_core::locale::guard::GUARD_SECRET_FILE;
use snap_core::tools::ListDir;
use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

/// 거부 안내 문구에 경로로 보이는 조각이 함께 표시되지 않는지 확인하는 창구.
fn notice_has_no_path(reason: &str, path_name: &str) -> bool {
    !reason.contains(path_name)
}

#[tokio::test]
async fn read_block_notice_omits_path_for_secret_file() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("nested/credentials.jsonc", r#"{ "api_keys": {} }"#);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "nested/credentials.jsonc"}))
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test rejects blocked file: {outcome}");
    };
    assert_eq!(
        reason, GUARD_SECRET_FILE,
        "blocked notice is the fixed text"
    );
    assert!(
        notice_has_no_path(reason, "credentials.jsonc"),
        "blocked notice carries no path: {reason}"
    );
}

#[tokio::test]
async fn write_block_notice_omits_path_for_outside_folder() {
    let workspace = crate::materials::Workspace::new();
    let outside = workspace
        .dir()
        .parent()
        .expect("test reads parent folder")
        .join("outside-target.txt");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": outside.display().to_string(), "content": "{}"}),
        )
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test rejects outside path: {outcome}");
    };
    assert_eq!(
        reason, GUARD_OUTSIDE_WORKING,
        "boundary notice is fixed text"
    );
    assert!(
        notice_has_no_path(reason, "outside-target.txt"),
        "boundary notice carries no path: {reason}"
    );
}

#[tokio::test]
async fn list_block_notice_omits_path_for_outside_folder() {
    let workspace = crate::materials::Workspace::new();
    let outside = workspace
        .dir()
        .parent()
        .expect("test reads parent folder")
        .join("outside-list");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ListDir
        .execute(&context, &json!({"path": outside.display().to_string()}))
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test rejects outside root: {outcome}");
    };
    assert!(
        notice_has_no_path(reason, "outside-list"),
        "list notice carries no path: {reason}"
    );
}
