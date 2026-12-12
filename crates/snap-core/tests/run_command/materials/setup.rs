//! 작업 폴더·설정·컨텍스트·도구 호출 재료. 실행 시험이 쓸 판을 조립하는 재료만 둠.
//! 가짜 승인자 재료는 `approver.rs`가 맡음.

use std::path::Path;
use std::path::PathBuf;

use serde_json::json;
use tokio_util::sync::CancellationToken;

use snap_core::agent::RecordedToolCall;
use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::tools::AsyncApprover;
use snap_core::tools::RunCommand;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolRegistry;
use snap_core::tools::background::BackgroundList;

use crate::materials::approver::AllowAll;

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("snap.jsonc")).expect("test config parses")
}

/// 실행·승인 기한을 정한 시험용 설정.
#[allow(clippy::expect_used)]
pub fn config_with_deadlines(run_seconds: u64, approval_seconds: u64) -> Config {
    let text = format!(
        "{{\"agent\": {{\"run_command_deadline\": {run_seconds}, \"approval_deadline\": {approval_seconds}}}}}"
    );
    config_from_str(&text, Path::new("snap.jsonc")).expect("test config parses")
}

/// 시험용 설정 폴더 아래 임시 작업 폴더.
pub struct Workspace {
    /// 임시 폴더를 들고 있는 값. 드롭으로 지워짐.
    _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로.
    dir: PathBuf,

    /// 도구 실행에 주입하는 사용자 설정 폴더 경로.
    config_dir: PathBuf,

    /// 컨텍스트에 주입하는 백그라운드 목록. 시험 동안 함께 살아 있음.
    background: BackgroundList,
}

impl Workspace {
    /// 빈 임시 작업 폴더와 그 아래 설정 폴더를 만듦.
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let root = temp.path();
        let dir = root.join("working");
        let config_dir = root.join("config");
        std::fs::create_dir_all(&dir).expect("test creates working folder");
        std::fs::create_dir_all(&config_dir).expect("test creates config folder");
        Self {
            _temp: temp,
            dir,
            config_dir,
            background: BackgroundList::new(),
        }
    }

    /// 작업 폴더 경로.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// 사용자 설정 폴더 경로.
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    /// 백그라운드 목록 참조.
    pub fn background(&self) -> &BackgroundList {
        &self.background
    }
}

/// 비동기 승인자를 얹은 시험용 컨텍스트.
pub fn context_with_approver<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    async_approver: &'a dyn AsyncApprover,
) -> ToolContext<'a> {
    ToolContext::with_async_approver(
        workspace.dir(),
        workspace.config_dir(),
        config,
        &AllowAll,
        async_approver,
        CancellationToken::new(),
        workspace.background(),
    )
}

/// 비동기 승인자 없이 만드는 시험용 컨텍스트.
pub fn context_without_approver<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
) -> ToolContext<'a> {
    ToolContext::new(
        workspace.dir(),
        workspace.config_dir(),
        config,
        &AllowAll,
        CancellationToken::new(),
        workspace.background(),
    )
}

/// 정지 신호를 정해 놓고 만드는 비동기 승인자 컨텍스트.
pub fn context_with_approver_and_cancel<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    async_approver: &'a dyn AsyncApprover,
    cancel: CancellationToken,
) -> ToolContext<'a> {
    ToolContext::with_async_approver(
        workspace.dir(),
        workspace.config_dir(),
        config,
        &AllowAll,
        async_approver,
        cancel,
        workspace.background(),
    )
}

/// `run_command`가 등록된 시험용 목록. 도구 구현 하나당 파일 하나 규칙을 따름.
pub fn command_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let register = registry.register(Box::new(RunCommand));
    assert!(register.is_ok(), "test registers run_command");
    registry
}

/// `run_command` 호출 하나. 인자 JSON 원문으로 만듦.
pub fn command_call(command: &str) -> RecordedToolCall {
    let arguments = json!({"command": command}).to_string();
    RecordedToolCall::new(None, "run_command", &arguments)
}
