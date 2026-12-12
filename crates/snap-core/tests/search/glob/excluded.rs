//! `glob` 고정 제외 시험. 패턴에 걸려도 `.git`·`target` 경로는 결과에서 빠지는지 확인함.

use serde_json::json;

use snap_core::tools::GlobPaths;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn glob_skips_fixed_excluded_folders() {
    let workspace = Workspace::new();
    workspace.write_file("src/main.rs", "본문");
    workspace.write_file(".git/main.rs", "본문");
    workspace.write_file("target/main.rs", "본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GlobPaths
        .execute(&context, &json!({"pattern": "**/*.rs"}))
        .await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test matches pattern");
    };
    assert!(content.contains("main.rs"), "matching path stays listed");
    assert!(
        content.contains("경로 수: 1"),
        "fixed excluded folders are not counted"
    );
}
