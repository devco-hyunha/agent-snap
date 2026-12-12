//! 목록 결과에서 비밀 파일이 빠지는지 확인하는 시험.

use serde_json::json;

use snap_core::tools::ListDir;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn list_dir_skips_blocked_files() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("keep.txt", "본문");
    workspace.write_file("snap.jsonc", "{}");
    workspace.write_file("nested/credentials.jsonc", r#"{ "api_keys": {} }"#);
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ListDir.execute(&context, &json!({})).await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test lists folder");
    };
    assert!(content.contains("keep.txt"), "normal file stays listed");
    assert!(
        !content.contains("snap.jsonc"),
        "blocked config file is not listed: {content}"
    );
    assert!(
        !content.contains("credentials.jsonc"),
        "blocked credentials file is not listed: {content}"
    );
}
