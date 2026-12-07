//! 계획 모드 시험 재료. 임시 폴더·가짜 도구 목록·가짜 승인자·컨텍스트 조립만 둔다.

use std::path::Path;

use tokio_util::sync::CancellationToken;

use snap_core::agent::RecordedToolCall;
use snap_core::config::Config;
use snap_core::consts::plan_mode::PlanMode;
use snap_core::tools::Approval;
use snap_core::tools::ApprovalFuture;
use snap_core::tools::Approver;
use snap_core::tools::AsyncApprover;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolRegistry;
use snap_core::tools::background::BackgroundList;
use snap_core::tools::success;

use crate::tools_fake_tool::FakeTool;

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    snap_core::config::config_from_str("{}", Path::new("test-snap.jsonc"))
        .expect("test config parses")
}

/// 항상 승인으로 답하는 가짜 승인자.
pub struct AlwaysApprove;

impl Approver for AlwaysApprove {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Approved
    }
}

/// 항상 승인으로 답하는 가짜 비동기 승인자. 승인 경로를 통과할 때 씀.
pub struct AlwaysApproveAsync;

impl AsyncApprover for AlwaysApproveAsync {
    fn request(&self, _action: snap_core::tools::ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Approved })
    }
}

/// 시험용 임시 작업 폴더와 설정 폴더. 드롭으로 지워짐.
pub struct Workspace {
    /// 임시 폴더를 들고 있는 값.
    _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로.
    dir: std::path::PathBuf,

    /// 사용자 설정 폴더 경로.
    config_dir: std::path::PathBuf,

    /// 컨텍스트에 주입하는 백그라운드 목록.
    background: BackgroundList,
}

impl Workspace {
    /// 빈 임시 작업 폴더와 설정 폴더를 만듦.
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let dir = temp.path().join("working");
        let config_dir = temp.path().join("config");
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
        self.dir.as_path()
    }

    /// 사용자 설정 폴더 경로.
    pub fn config_dir(&self) -> &Path {
        self.config_dir.as_path()
    }

    /// 백그라운드 목록 참조.
    pub fn background(&self) -> &BackgroundList {
        &self.background
    }
}

/// 쓰기·읽기 가짜 도구를 등록한 목록.
pub fn registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let register = registry.register(Box::new(FakeTool::new(
        "write_thing",
        true,
        success("write-mark".to_owned()),
    )));
    assert!(register.is_ok(), "test registers write tool");
    let register = registry.register(Box::new(FakeTool::new(
        "read_thing",
        false,
        success("read-mark".to_owned()),
    )));
    assert!(register.is_ok(), "test registers read tool");
    registry
}

/// 쓰기 도구 호출 하나.
pub fn write_call() -> RecordedToolCall {
    RecordedToolCall::new(None, "write_thing", "{}")
}

/// 읽기 도구 호출 하나.
pub fn read_call() -> RecordedToolCall {
    RecordedToolCall::new(None, "read_thing", "{}")
}

/// 작업 폴더·설정·승인자·계획 모드 단계를 주입한 시험용 컨텍스트.
pub fn context_with<'a>(
    working_dir: &'a Path,
    config_dir: &'a Path,
    config: &'a Config,
    approver: &'a dyn Approver,
    background: &'a BackgroundList,
    mode: PlanMode,
) -> ToolContext<'a> {
    let context = ToolContext::new(
        working_dir,
        config_dir,
        config,
        approver,
        CancellationToken::new(),
        background,
    );
    context.swap_plan_mode(mode);
    context
}

/// 비동기 승인자를 얹은 시험용 컨텍스트. 승인 경로 통과 확인에 씀.
pub fn context_with_async<'a>(
    working_dir: &'a Path,
    config_dir: &'a Path,
    config: &'a Config,
    approver: &'a dyn Approver,
    async_approver: &'a dyn AsyncApprover,
    background: &'a BackgroundList,
    mode: PlanMode,
) -> ToolContext<'a> {
    let context = ToolContext::with_async_approver(
        working_dir,
        config_dir,
        config,
        approver,
        async_approver,
        CancellationToken::new(),
        background,
    );
    context.swap_plan_mode(mode);
    context
}
