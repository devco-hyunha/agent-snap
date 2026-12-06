//! 파일·목록·검색·차단 시험이 함께 쓰는 설정·폴더 재료. 설정·임시 작업 폴더·컨텍스트 조립만 둠.
//! 승인자 재료는 `approver`가 담당.
//! 트리에 고유한 재료(추가 창구·상수)는 각 트리의 재료 파일이 공용 위에 얹음.

use std::path::Path;
use std::path::PathBuf;

use tokio_util::sync::CancellationToken;

use snap_core::config::Config;
use snap_core::config::config_dir_in;
use snap_core::config::config_from_str;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;

use crate::approver::AllowAll;

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("snap.jsonc")).expect("test config parses")
}

/// 작업·설정 폴더를 아래에 두는 시험용 임시 폴더.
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
    ///
    /// 설정 폴더는 `config_dir_in` 조립으로 만듦.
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

    /// 작업 폴더에 텍스트 파일을 쓰고 그 경로를 돌려줌. 부모 폴더가 없으면 함께 만듦.
    #[allow(clippy::expect_used)]
    pub fn write_file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.dir.join(name);
        create_parent(&path);
        std::fs::write(&path, text).expect("test writes file");
        path
    }

    /// 사용자 설정 폴더에 텍스트 파일을 쓰고 그 경로를 돌려줌.
    #[allow(clippy::expect_used)]
    pub fn write_config_file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.config_dir.join(name);
        std::fs::write(&path, text).expect("test writes config file");
        path
    }
}

/// 파일 경로의 부모 폴더를 만듦.
#[allow(clippy::expect_used)]
pub fn create_parent(path: &Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("test creates parent folder");
    }
}

/// 시험용 컨텍스트. 작업 폴더·설정 폴더·설정·승인자를 한곳에 주입.
/// 정지 신호는 미정지 새 토큰 사용.
pub fn context_of<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    approver: &'a AllowAll,
) -> ToolContext<'a> {
    context_of_with_cancel(workspace, config, approver, CancellationToken::new())
}

/// 정지 신호를 정해 놓고 만드는 시험용 컨텍스트.
pub fn context_of_with_cancel<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    approver: &'a AllowAll,
    cancel: CancellationToken,
) -> ToolContext<'a> {
    ToolContext::new(
        workspace.dir(),
        workspace.config_dir(),
        config,
        approver,
        cancel,
        workspace.background(),
    )
}
