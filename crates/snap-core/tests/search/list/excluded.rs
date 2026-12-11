//! `list_dir` 고정 제외 시험. `.git`·`target`이 결과에서 빠지는지 확인.
//! 숨김 항목 거르기는 ripgrep 기본 동작에 둠. 숨김 표시는 OS마다 달라 이 시험은 두 OS에서 같은 규칙만 확인.

use serde_json::json;

use snap_core::tools::ListDir;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn list_dir_skips_fixed_excluded_folders() {
    let workspace = Workspace::new();
    workspace.write_file("keep.txt", "본문");
    workspace.write_file(".git/config", "본문");
    workspace.write_file("target/app.exe", "본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ListDir.execute(&context, &json!({})).await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test lists folder");
    };
    assert!(content.contains("keep.txt"), "normal file stays listed");
    assert!(
        !content.contains(".git/config"),
        "fixed excluded folder is not listed"
    );
    assert!(
        !content.contains("target/app.exe"),
        "target folder is not listed"
    );
}

#[tokio::test]
async fn list_dir_lists_subfolder_paths() {
    let workspace = Workspace::new();
    workspace.write_file("src/main.rs", "본문");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ListDir.execute(&context, &json!({})).await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test lists folder");
    };
    assert!(
        content.contains("src") && content.contains("main.rs"),
        "subfolder items are listed"
    );
}
