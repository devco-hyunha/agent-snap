//! 부모 탈출·재파점 거부 시험. 탈출 폴더 아래 경로와 기존 링크 배타 생성을 거부함.
//!
//! 링크 만들기 권한이 없는 환경에서는 시험을 건너뜀.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn write_rejects_path_under_escaping_symlink_folder() {
    let workspace = crate::materials::Workspace::new();
    let outside = workspace
        .dir()
        .parent()
        .expect("test reads parent folder")
        .join("snap-open-parent-dir");
    std::fs::create_dir_all(&outside).expect("test creates outside folder");
    if workspace.link_dir_in_working("escape", &outside).is_none() {
        let _ = std::fs::remove_dir_all(&outside);
        return;
    }
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": "escape/new.txt", "content": "본문"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "path under escaping symlink folder is rejected: {outcome}"
    );
    assert!(
        !outside.join("new.txt").exists(),
        "outside folder stays without the written file"
    );
    let _ = std::fs::remove_dir_all(&outside);
}

#[tokio::test]
async fn write_rejects_exclusive_create_on_existing_symlink() {
    let workspace = crate::materials::Workspace::new();
    let target = workspace.write_file("keep.txt", "원문");
    if workspace.link_in_working("link.txt", &target).is_none() {
        return;
    }
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile
        .execute(&context, &json!({"path": "link.txt", "content": "바꿈"}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "existing symlink is not opened for write: {outcome}"
    );
    let keep = std::fs::read_to_string(&target).expect("test reads keep file");
    assert_eq!(keep, "원문", "link target stays unchanged");
}
