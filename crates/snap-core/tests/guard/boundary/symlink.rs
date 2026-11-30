//! 심볼릭 링크 경계 시험. 링크 대상이 작업 폴더 밖이면 읽기·쓰기를 거부하는지 확인함.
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

#[test]
fn read_rejects_symlink_pointing_outside_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let outside = workspace
        .dir()
        .parent()
        .expect("test reads parent folder")
        .join("secret-target.txt");
    std::fs::write(&outside, "바깥 본문").expect("test writes outside file");
    if workspace.link_in_working("link.txt", &outside).is_none() {
        return;
    }
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = ReadFile.execute(&context, &json!({"path": "link.txt"}));

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "symlink outside the working folder is rejected: {outcome}"
    );
}

#[test]
fn read_accepts_symlink_pointing_inside_working_folder() {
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

    let outcome = ReadFile.execute(&context, &json!({"path": "inner-link.txt"}));

    assert!(
        !matches!(outcome, ToolOutcome::Failure { .. }),
        "symlink inside the working folder is allowed: {outcome}"
    );
}

#[test]
fn write_rejects_symlink_pointing_outside_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let outside = workspace
        .dir()
        .parent()
        .expect("test reads parent folder")
        .join("secret-write-target.txt");
    std::fs::write(&outside, "바깥 본문").expect("test writes outside file");
    if workspace
        .link_in_working("write-link.txt", &outside)
        .is_none()
    {
        return;
    }
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);

    let outcome = WriteFile.execute(
        &context,
        &json!({"path": "write-link.txt", "content": "추가를 시도한 본문"}),
    );

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "symlink outside the working folder is not writable: {outcome}"
    );
    let outside_text = std::fs::read_to_string(&outside).expect("test reads outside file");
    assert_eq!(
        outside_text, "바깥 본문",
        "outside file keeps its original text"
    );
}
