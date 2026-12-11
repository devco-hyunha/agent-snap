//! 읽기 안내 시험. 빈 파일과 `offset` 초과 안내 문구를 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn read_empty_file_answers_notice() {
    let workspace = Workspace::new();
    workspace.write_file("empty.txt", "");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "empty.txt"}))
        .await;

    let ToolOutcome::Success { content } = &outcome else {
        panic!("test answers empty file");
    };
    assert!(content.contains("비어"), "empty file gets the notice");
}

#[tokio::test]
async fn read_offset_past_end_answers_notice_with_line_total() {
    let workspace = Workspace::new();
    workspace.write_file("three.txt", "1\n2\n3");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "three.txt", "offset": "9"}))
        .await;

    let ToolOutcome::Failure { reason } = &outcome else {
        panic!("test answers offset past end");
    };
    assert!(reason.contains("3"), "notice states the file line total");
}
