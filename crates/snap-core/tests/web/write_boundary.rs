//! 웹 쓰기 도구 경계 시험. 작업 폴더 밖 경로·차단 파일을 업로드 전에 거부.

use serde_json::json;

use snap_core::locale::guard::GUARD_OUTSIDE_WORKING;
use snap_core::locale::guard::GUARD_SECRET_FILE;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::WebWrite;

use crate::approver::AllowAll;
use crate::context::server_with_sync;
use crate::materials::Workspace;
use crate::materials::config;

/// 작업 폴더 밖 경로는 업로드 전에 거부.
#[tokio::test]
async fn write_rejects_path_outside_working_dir() {
    let server = server_with_sync(b"ok".to_vec(), Some("text/plain".into()));
    let url = format!("{}/upload", server.base_url());
    let workspace = Workspace::new();
    let tool = WebWrite;

    let outcome = tool
        .execute(
            &workspace.context(&config(), &AllowAll),
            &json!({"url": url, "path": "../outside.txt"}),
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
    assert!(
        server.server.requests().is_empty(),
        "rejected upload must not reach the server"
    );
    server.stop();
}

/// 차단 파일(`.env` 계열)은 업로드 전에 거부.
#[tokio::test]
async fn write_rejects_blocked_secret_file() {
    let server = server_with_sync(b"ok".to_vec(), Some("text/plain".into()));
    let url = format!("{}/upload", server.base_url());
    let workspace = Workspace::new();
    let secret = workspace.file(".env", "TOKEN=value");
    let tool = WebWrite;

    let outcome = tool
        .execute(
            &workspace.context(&config(), &AllowAll),
            &json!({"url": url, "path": secret}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "secret file is rejected: {outcome}"
    );
    assert!(
        outcome.to_string().contains(GUARD_SECRET_FILE.as_str()),
        "rejection uses the secret-file locale key: {outcome}"
    );
    assert!(
        server.server.requests().is_empty(),
        "rejected upload must not reach the server"
    );
    server.stop();
}

/// 업로드할 파일이 없으면 거부.
#[tokio::test]
async fn write_rejects_missing_file() {
    let server = server_with_sync(b"ok".to_vec(), Some("text/plain".into()));
    let url = format!("{}/upload", server.base_url());
    let workspace = Workspace::new();
    let tool = WebWrite;

    let outcome = tool
        .execute(
            &workspace.context(&config(), &AllowAll),
            &json!({"url": url, "path": "no-such-file.txt"}),
        )
        .await;

    assert!(
        matches!(outcome, ToolOutcome::Failure { .. }),
        "missing file is rejected: {outcome}"
    );
    assert!(
        server.server.requests().is_empty(),
        "upload of a missing file must not reach the server"
    );
    server.stop();
}
