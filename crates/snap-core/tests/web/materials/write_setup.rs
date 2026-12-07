//! 웹 쓰기 시험 재료 조립. `web_write` 등록 목록과 쓰기 도구 호출 조립을 맡음.
//! 승인자가 주입된 컨텍스트 조립은 쓰기 승인 경로를 타므로 `write_setup`에 둠.

use serde_json::json;
use snap_core::agent::RecordedToolCall;
use snap_core::config::Config;
use snap_core::tools::AsyncApprover;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolRegistry;
use snap_core::tools::WebWrite;
use tokio_util::sync::CancellationToken;

use crate::approver::AllowAll;
use crate::materials::Workspace;

/// `web_write`가 등록된 시험용 등록 목록.
#[allow(clippy::expect_used)]
pub fn write_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(WebWrite))
        .expect("test registers web_write");
    registry
}

/// `web_write` 호출 하나. 인자 JSON 원문으로 만듦.
pub fn write_call(path: &std::path::Path, url: &str) -> RecordedToolCall {
    let arguments = json!({"url": url, "path": path.display().to_string()}).to_string();
    RecordedToolCall::new(None, "web_write", &arguments)
}

/// 비동기 승인자를 주입한 웹 쓰기 시험용 컨텍스트. 승인 판별은 비동기 계약만 타므로 이 한 칸이면 충분.
pub fn write_context_with_approver<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    async_approver: &'a dyn AsyncApprover,
) -> ToolContext<'a> {
    ToolContext::with_async_approver(
        &workspace.dir,
        &workspace.config_dir,
        config,
        &AllowAll,
        async_approver,
        CancellationToken::new(),
        &workspace.background,
    )
}
