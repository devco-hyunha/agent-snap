//! `.git` 접미 이름 쓰기 허용 시험.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::WriteFile;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn write_allows_git_suffix_name() {
    let workspace = Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": "notes.git", "content": "본문"}))
        .await;

    assert_eq!(
        workspace.read_file("notes.git"),
        "본문",
        "name ending with .git is not a .git path: {outcome}"
    );
}
