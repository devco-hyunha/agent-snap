//! 안 가리키기 링크 거부 시험. 작업 폴더 안을 가리키는 링크의 읽기·쓰기를 거부함.
//!
//! 링크 만들기 권한이 없는 환경에서는 시험을 건너뜀.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn read_rejects_symlink_pointing_inside_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let target = workspace.write_file("inside.txt", "안 본문");
    if workspace
        .link_in_working("inner-link.txt", &target)
        .is_none()
    {
        return;
    }
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile
        .execute(&context, &json!({"path": "inner-link.txt"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "symlink inside the working folder is rejected on open: {outcome}"
    );
}

#[tokio::test]
async fn write_rejects_symlink_pointing_inside_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let target = workspace.write_file("keep.txt", "원문");
    if workspace
        .link_in_working("write-inner.txt", &target)
        .is_none()
    {
        return;
    }
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": "write-inner.txt", "content": "바꿈"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "symlink inside the working folder is not writable: {outcome}"
    );
    let keep = std::fs::read_to_string(&target).expect("test reads keep file");
    assert_eq!(keep, "원문", "link target keeps its original text");
}
