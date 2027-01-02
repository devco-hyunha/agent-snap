//! 심볼 도구 경계 시험. 작업 폴더 밖 경로·차단 파일을 쓰기 전에 거부.
//! `.git` 경로 거부는 `boundary_git`이 맡음.

use serde_json::json;

use snap_core::locale::guard::GUARD_OUTSIDE_WORKING;
use snap_core::locale::guard::GUARD_SECRET_FILE;
use snap_core::tools::FindSymbol;
use snap_core::tools::ReplaceSymbol;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::Workspace;
use crate::materials::config;

/// 작업 폴더 밖 경로는 읽기 도구도 거부.
#[tokio::test]
async fn read_rejects_path_outside_working_dir() {
    let workspace = Workspace::new();
    let tool = FindSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": "../outside.rs", "symbol": "helper"}),
        )
        .await;

    assert!(
        outcome.to_string().contains(GUARD_OUTSIDE_WORKING.as_str()),
        "outside path is rejected: {outcome}"
    );
}

/// 차단 파일(`.env` 계열)은 읽기 도구도 거부.
#[tokio::test]
async fn read_rejects_blocked_secret_file() {
    let workspace = Workspace::new();
    let secret = workspace.file(".env", "TOKEN=value");
    let tool = FindSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": secret.display().to_string(), "symbol": "TOKEN"}),
        )
        .await;

    assert!(
        outcome.to_string().contains(GUARD_SECRET_FILE.as_str()),
        "secret file is rejected: {outcome}"
    );
}

/// 쓰기 도구는 작업 폴더 밖 경로도 거부.
#[tokio::test]
async fn write_rejects_path_outside_working_dir() {
    let workspace = Workspace::new();
    let tool = snap_core::tools::RenameSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({"path": "../outside.py", "symbol": "old", "new_name": "new"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "outside path is rejected: {outcome}"
    );
    assert!(
        outcome.to_string().contains(GUARD_OUTSIDE_WORKING.as_str()),
        "rejection uses the outside-working locale key: {outcome}"
    );
}

/// 쓰기 도구는 차단 파일도 거부.
#[tokio::test]
async fn write_rejects_blocked_secret_file() {
    let workspace = Workspace::new();
    let secret = workspace.file(".env", "TOKEN=value");
    let tool = ReplaceSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({
                "path": secret.display().to_string(),
                "symbol": "TOKEN",
                "replacement": "other",
            }),
        )
        .await;

    assert!(
        outcome.to_string().contains(GUARD_SECRET_FILE.as_str()),
        "secret file write is rejected: {outcome}"
    );
}
