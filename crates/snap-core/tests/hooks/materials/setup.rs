//! 훅 시험의 임시 폴더·컨텍스트 재료. 설정 파싱과 승인자 주입 컨텍스트 조립을 맡음.

use std::path::Path;

use tokio_util::sync::CancellationToken;

use snap_core::config::Config;
use snap_core::tools::AsyncApprover;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;

use super::approver::NeverApprove;

/// 빈 설정 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    snap_core::config::config_from_str("{}", Path::new("test-hooks.jsonc"))
        .expect("test config parses")
}

/// 시험용 임시 작업 폴더. 드롭 시 삭제됨.
pub struct Workspace {
    /// 임시 폴더를 들고 있는 값.
    _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로.
    dir: std::path::PathBuf,

    /// 컨텍스트에 주입하는 백그라운드 목록.
    background: BackgroundList,
}

impl Workspace {
    /// 빈 임시 작업 폴더를 만듦.
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let dir = temp.path().join("working");
        std::fs::create_dir_all(&dir).expect("test creates working folder");
        Self {
            _temp: temp,
            dir,
            background: BackgroundList::new(),
        }
    }

    /// 작업 폴더 경로.
    pub fn dir(&self) -> &Path {
        self.dir.as_path()
    }

    /// 백그라운드 목록 참조.
    pub fn background(&self) -> &BackgroundList {
        &self.background
    }

    /// 작업 폴더 루트에 AGENTS.md 하나를 씀.
    #[allow(clippy::expect_used)]
    pub fn write_rules(&self, text: &str) {
        std::fs::write(self.dir.join("AGENTS.md"), text).expect("test writes rules file");
    }
}

/// 비동기 승인자를 얹은 시험용 컨텍스트.
pub fn context_with_async<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    async_approver: &'a dyn AsyncApprover,
) -> ToolContext<'a> {
    ToolContext::with_async_approver(
        workspace.dir(),
        workspace.dir(),
        config,
        &NeverApprove,
        async_approver,
        CancellationToken::new(),
        workspace.background(),
    )
}

/// 승인자를 안 주입한 시험용 컨텍스트. 승인자 미주입 거부 확인용.
pub fn context_without_approver<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
) -> ToolContext<'a> {
    ToolContext::new(
        workspace.dir(),
        workspace.dir(),
        config,
        &NeverApprove,
        CancellationToken::new(),
        workspace.background(),
    )
}
