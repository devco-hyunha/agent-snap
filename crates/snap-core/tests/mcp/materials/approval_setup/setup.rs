//! 승인 경로 시험의 기본 재료. 임시 폴더·설정 파싱·비동기 승인자 컨텍스트 조립을 맡음.

use std::path::Path;

use snap_core::config::Config;
use snap_core::config::config_dir_in;
use snap_core::config::config_from_str;
use snap_core::tools::AsyncApprover;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

use crate::common_approver::AllowAll;

/// 기본 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("snap.jsonc")).expect("test config parses")
}

/// 비동기 승인자를 주입한 시험용 컨텍스트.
pub fn context_with_approver<'a>(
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

/// 시험용 임시 폴더. 작업 폴더·설정 폴더·백그라운드 목록을 함께 들고 있음.
pub struct Workspace {
    /// 임시 폴더를 들고 있는 값. 드롭으로 지워짐.
    _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로.
    pub dir: std::path::PathBuf,

    /// 도구 실행에 주입하는 사용자 설정 폴더 경로.
    pub config_dir: std::path::PathBuf,

    /// 컨텍스트에 주입하는 백그라운드 목록.
    pub background: BackgroundList,
}

impl Workspace {
    /// 빈 임시 작업 폴더와 그 아래 설정 폴더를 만듦.
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let root = temp.path();
        let dir = root.join("working");
        let config_dir = config_dir_in(root);
        std::fs::create_dir_all(&dir).expect("test creates working folder");
        std::fs::create_dir_all(&config_dir).expect("test creates config folder");
        Self {
            _temp: temp,
            dir,
            config_dir,
            background: BackgroundList::new(),
        }
    }
}
