//! 읽기 상한 안 시험. 상한 아래 본문을 통째로 주는지 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn read_returns_whole_file_under_limits() {
    let workspace = Workspace::new();
    workspace.write_file("short.txt", "첫 줄\n둘째 줄");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "short.txt"}))
        .await;

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "첫 줄\n둘째 줄".to_owned()
        },
        "under limits returns whole file"
    );
}
