//! 일반 파일 열기 왕복 시험. 링크 없는 읽기·쓰기·새 파일 배타 생성을 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn plain_file_read_write_roundtrip() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("keep.txt", "처음");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let read = ReadFile
        .execute(&context, &json!({"path": "keep.txt"}))
        .await;
    assert!(
        !matches!(read, ToolOutcome::Failure { .. }),
        "plain file opens for read: {read}"
    );

    let write = WriteFile
        .execute(&context, &json!({"path": "keep.txt", "content": "바꿈"}))
        .await;
    assert!(
        !matches!(write, ToolOutcome::Failure { .. }),
        "plain file opens for write: {write}"
    );
    let text =
        std::fs::read_to_string(workspace.dir().join("keep.txt")).expect("test reads written file");
    assert_eq!(text, "바꿈");
}

#[tokio::test]
async fn create_exclusive_writes_new_file() {
    let workspace = crate::materials::Workspace::new();
    workspace.write_file("inner/anchor.txt", "기준");
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": "inner/new.txt", "content": "새 본문"}),
        )
        .await;

    assert!(
        !matches!(outcome, ToolOutcome::Failure { .. }),
        "new file exclusive create succeeds: {outcome}"
    );
    let text = std::fs::read_to_string(workspace.dir().join("inner/new.txt"))
        .expect("test reads new file");
    assert_eq!(text, "새 본문");
}
