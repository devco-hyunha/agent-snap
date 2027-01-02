//! `.git` 경로 쓰기 거부 시험. 쓰기 도구가 `.git` 하위 경로를 쓰기 전에 거부.

use serde_json::json;

use snap_core::locale::guard::GUARD_GIT_WRITE;
use snap_core::tools::ReplaceSymbol;
use snap_core::tools::Tool;

use crate::materials::Workspace;
use crate::materials::config;

/// `.git` 경로는 쓰기 도구가 거부.
#[tokio::test]
async fn write_rejects_git_path() {
    let workspace = Workspace::new();
    let tool = ReplaceSymbol;

    let outcome = tool
        .execute(
            &workspace.context(&config()),
            &json!({
                "path": ".git/hooks/sample.py",
                "symbol": "hook",
                "replacement": "pass\n",
            }),
        )
        .await;

    assert!(
        outcome.to_string().contains(GUARD_GIT_WRITE.as_str()),
        "git path write is rejected: {outcome}"
    );
}
