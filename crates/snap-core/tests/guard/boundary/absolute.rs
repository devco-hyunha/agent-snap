//! 절대 경로 거부 시험. 작업 폴더 밖 절대 경로를 읽기·쓰기에서 거부하는지 확인함.

use serde_json::json;

use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WriteFile;

use crate::materials::approver;
use crate::materials::config;
use crate::materials::context_of;

#[tokio::test]
async fn read_rejects_absolute_path_outside_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let outside = workspace.dir().parent().expect("test reads parent folder");
    let target = outside.join("outside.txt");
    std::fs::write(&target, "바깥 본문").expect("test writes outside file");

    let outcome = ReadFile
        .execute(&context, &json!({"path": target.display().to_string()}))
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "absolute path outside the working folder is rejected: {outcome}"
    );
}

#[tokio::test]
async fn write_rejects_absolute_path_outside_working_folder() {
    let workspace = crate::materials::Workspace::new();
    let config = config();
    let approver = approver();
    let context = context_of(&workspace, &config, &approver);
    let target = workspace
        .dir()
        .parent()
        .expect("test reads parent folder")
        .join("absolute-write.txt");

    let outcome = WriteFile
        .execute(
            &context,
            &json!({"path": target.display().to_string(), "content": "본문"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "absolute path outside the working folder is rejected: {outcome}"
    );
    assert!(!target.exists(), "no file is written outside");
}
