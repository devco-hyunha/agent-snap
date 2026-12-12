//! 목록 결과에서 `.env` 계열이 빠지는지 확인하는 시험.

use serde_json::json;

use snap_core::tools::ListDir;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn list_dir_skips_env_files() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("keep.txt", "본문");
    workspace.write_file(".env", "SECRET=1");
    workspace.write_file(".env.local", "SECRET=1");
    workspace.write_file("nested/.env.production", "SECRET=1");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ListDir.execute(&context, &json!({})).await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test lists folder: {outcome}");
    };
    assert!(content.contains("keep.txt"), "normal file stays listed");
    assert!(
        !content.contains(".env"),
        "env file is not listed: {content}"
    );
}
