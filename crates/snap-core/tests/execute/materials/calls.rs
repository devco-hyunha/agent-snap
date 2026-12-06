//! `execute` 스크립트 실행 호출 재료. 실행 결과 본문을 돌려주는 창구만 맡음.

use std::path::Path;

use serde_json::json;

use snap_core::tools::ExecuteScript;
use snap_core::tools::ScriptLimits;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;

use crate::materials::ApproveAll;
use crate::materials::Kit;
use crate::materials::config;
use crate::materials::config_with;

/// `execute`를 스크립트 문자열로 돌려 결과 본문.
pub fn run(registry: snap_core::tools::ToolRegistry, working_dir: &Path, script: &str) -> String {
    let config = config();
    let approver = ApproveAll;
    let kit = Kit::new();
    let context = kit.context(working_dir, &config, &approver);
    let tool = ExecuteScript::new(registry);
    let outcome = tool.execute(&context, &json!({"script": script}));
    match outcome {
        ToolOutcome::Success { content } => content,
        ToolOutcome::Failure { reason } => reason,
        ToolOutcome::Truncated { content, .. } => content,
    }
}

/// 시간 상한이 걸린 설정으로 `execute`를 돌려 결과 본문.
pub fn run_with_timeout(
    registry: snap_core::tools::ToolRegistry,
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
    let tool = ExecuteScript::new(registry);
    let outcome = tool.execute(&context, &json!({"script": script}));
    match outcome {
        ToolOutcome::Success { content } => content,
        ToolOutcome::Failure { reason } => reason,
        ToolOutcome::Truncated { content, .. } => content,
    }
}

/// 한도로 스크립트를 돌려 멈춤 사유 한 줄을 만드는 창구.
pub fn run_with_limits(
    registry: snap_core::tools::ToolRegistry,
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
