//! `execute` 스크립트 실행 호출 재료. 실행 결과 본문을 돌려주는 창구만 맡음.

use std::path::Path;

use serde_json::json;

use snap_core::tools::AsyncApprover;
use snap_core::tools::ExecuteScript;
use snap_core::tools::ScriptLimits;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::ToolRegistry;

use crate::materials::ApproveAll;
use crate::materials::Kit;
use crate::materials::config;
use crate::materials::config_with;

/// `execute`를 스크립트 문자열로 돌려 결과 본문.
pub async fn run(registry: ToolRegistry, working_dir: &Path, script: &str) -> String {
    let config = config();
    let approver = ApproveAll;
    let kit = Kit::new();
    let context = kit.context(working_dir, &config, &approver);
    body(&ExecuteScript::new(registry), &context, script).await
}

/// 비동기 승인자를 주입해 `execute`를 돌려 결과 본문. 승인 게이트 경로를 보는 시험이 씀.
pub async fn run_with_approver(
    registry: ToolRegistry,
    working_dir: &Path,
    script: &str,
    async_approver: &dyn AsyncApprover,
) -> String {
    let config = config();
    let approver = ApproveAll;
    let kit = Kit::new();
    let context = kit.context_with_async(working_dir, &config, &approver, async_approver);
    body(&ExecuteScript::new(registry), &context, script).await
}

/// 비동기 승인자와 승인 기한을 주입해 `execute`를 돌려 결과 본문. 승인 기한 경로를 보는 시험이 씀.
pub async fn run_with_approver_and_deadline(
    registry: ToolRegistry,
    working_dir: &Path,
    script: &str,
    async_approver: &dyn AsyncApprover,
    deadline_seconds: u64,
) -> String {
    let config = config_with(&format!(
        r#"{{"agent":{{"approval_deadline":{deadline_seconds}}}}}"#
    ));
    let approver = ApproveAll;
    let kit = Kit::new();
    let context = kit.context_with_async(working_dir, &config, &approver, async_approver);
    body(&ExecuteScript::new(registry), &context, script).await
}

/// 시간 상한이 걸린 설정으로 `execute`를 돌려 결과 본문.
pub async fn run_with_timeout(
    registry: ToolRegistry,
    working_dir: &Path,
    script: &str,
    seconds: u64,
) -> String {
    let config = config_with(&format!(
        r#"{{"agent":{{"script_timeout_seconds":{seconds}}}}}"#
    ));
    let approver = ApproveAll;
    let kit = Kit::new();
    let context = kit.context(working_dir, &config, &approver);
    body(&ExecuteScript::new(registry), &context, script).await
}

/// 한도로 스크립트를 돌려 멈춤 사유 한 줄을 만드는 창구.
pub fn run_with_limits(
    registry: ToolRegistry,
    working_dir: &Path,
    script: &str,
    limits: ScriptLimits,
) -> String {
    let config = config();
    let approver = ApproveAll;
    let kit = Kit::new();
    let context = kit.context(working_dir, &config, &approver);
    match snap_core::tools::run_script(&registry, &context, limits, script) {
        (snap_core::tools::ScriptOutcome::Done { .. }, _) => String::new(),
        (snap_core::tools::ScriptOutcome::Stopped { reason }, _) => reason,
    }
}

/// 도구 실행 결과를 시험이 읽는 본문 한 덩어리로 바꿈.
async fn body(
    tool: &ExecuteScript,
    context: &snap_core::tools::ToolContext<'_>,
    script: &str,
) -> String {
    let outcome = tool.execute(context, &json!({"script": script})).await;
    match outcome {
        ToolOutcome::Success { content } => content,
        ToolOutcome::Failure { reason } => reason,
        ToolOutcome::Truncated { content, .. } => content,
    }
}
