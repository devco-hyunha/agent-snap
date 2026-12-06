//! `execute` 시험 재료. 설정·승인자·컨텍스트·작업 폴더·실행 호출 재료.

use std::path::Path;
use std::path::PathBuf;

use serde_json::json;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::tools::Approval;
use snap_core::tools::Approver;
use snap_core::tools::ExecuteScript;
use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;
use tokio_util::sync::CancellationToken;

/// 항상 승인으로 답하는 승인자. 읽기 전용 도구 시험에는 승인이 필요 없음.
pub struct ApproveAll;

impl Approver for ApproveAll {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Approved
    }
}

/// 빈 설정 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("test-execute.jsonc")).expect("test config parses")
}

/// `agent` 값이 들어간 설정 텍스트로 만듦.
#[allow(clippy::expect_used)]
pub fn config_with(text: &str) -> Config {
    config_from_str(text, Path::new("test-execute.jsonc")).expect("test config parses")
}

/// 시험용 작업 폴더를 만들고 파일 하나를 미리 넣어 만듦.
#[allow(clippy::expect_used)]
pub fn working_dir_with_file(name: &str, content: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("snap-execute-{}", file_name_hash(name, content)));
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(dir.join(name), content).expect("test writes fixture file");
    dir
}

/// 이름과 내용으로 시험 폴더 이름을 정하는 짧은 표식.
fn file_name_hash(name: &str, content: &str) -> String {
    let mut sum = 0usize;
    for byte in name.bytes().chain(content.bytes()) {
        sum = sum.wrapping_add(usize::from(byte));
    }
    sum.to_string()
}

/// 시험용 컨텍스트. 작업 폴더·설정·승인자를 한데 묶음.
pub fn context<'a>(
    working_dir: &'a Path,
    config: &'a Config,
    approver: &'a ApproveAll,
) -> ToolContext<'a> {
    ToolContext::new(
        working_dir,
        working_dir,
        config,
        approver,
        CancellationToken::new(),
    )
}

/// `execute`를 스크립트 문자열로 돌려 결과 본문.
pub fn run(registry: snap_core::tools::ToolRegistry, working_dir: &Path, script: &str) -> String {
    let config = config();
    let approver = ApproveAll;
    let context = context(working_dir, &config, &approver);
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
    let context = context(working_dir, &config, &approver);
    let tool = ExecuteScript::new(registry);
    let outcome = tool.execute(&context, &json!({"script": script}));
    match outcome {
        ToolOutcome::Success { content } => content,
        ToolOutcome::Failure { reason } => reason,
        ToolOutcome::Truncated { content, .. } => content,
    }
}
