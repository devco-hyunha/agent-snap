//! `grep` 고정 제외 시험. 검색 대상에서 `.git`·`target` 경로가 빠지는지 확인함.

use serde_json::json;

use snap_core::tools::GrepText;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn grep_skips_fixed_excluded_folders() {
    let workspace = Workspace::new();
    workspace.write_file("src/a.txt", "alpha\n");
    workspace.write_file(".git/a.txt", "alpha\n");
    workspace.write_file("target/a.txt", "alpha\n");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = GrepText
        .execute(&context, &json!({"pattern": "alpha"}))
        .await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test searches folder");
    };
    assert!(
        content.contains("매치 줄 수: 1"),
        "only the normal file is searched"
    );
    assert!(
        content.contains("src") && content.contains("a.txt"),
        "normal file result is listed"
    );
}
