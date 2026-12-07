//! 웹 도구 시험 재료 조립. 읽기·쓰기 시험이 함께 쓰는 설정 파싱과 임시 폴더 구조체,
//! 읽기 시험용 컨텍스트 조립을 맡음.
//! 읽기 시험 승인자는 `common/approver`, 쓰기 시험 승인자는 `approver`(비동기) 경로나열이 담당.

use std::path::Path;

use snap_core::config::Config;
use snap_core::config::config_dir_in;
use snap_core::config::config_from_str;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

use crate::approver::AllowAll;

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("snap.jsonc")).expect("test config parses")
}

/// 웹 읽기 시험용 임시 폴더. 작업 폴더·설정 폴더·백그라운드 목록을 함께 들고 있음.
pub struct Workspace {
    /// 임시 폴더를 들고 있는 값. 드롭으로 지워짐.
    _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로. 쓰기 재료 조립도 함께 읽음.
    pub(crate) dir: std::path::PathBuf,

    /// 도구 실행에 주입하는 사용자 설정 폴더 경로. 쓰기 재료 조립도 함께 읽음.
    pub(crate) config_dir: std::path::PathBuf,

    /// 컨텍스트에 주입하는 백그라운드 목록. 시험 동안 함께 살아 있음.
    pub(crate) background: BackgroundList,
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

    /// 웹 읽기 도구 컨텍스트를 만듦. 설정·승인자는 호출자가 넘김.
    pub fn context<'a>(&'a self, config: &'a Config, approver: &'a AllowAll) -> ToolContext<'a> {
        ToolContext::new(
            &self.dir,
            &self.config_dir,
            config,
            approver,
            CancellationToken::new(),
            &self.background,
        )
    }

    /// 작업 폴더 안에 파일을 만들고 경로를 돌려줌. 내용 그대로 씀.
    #[allow(clippy::expect_used)]
    pub fn file(&self, name: &str, content: &str) -> std::path::PathBuf {
        let path = self.dir.join(name);
        std::fs::write(&path, content).expect("test writes upload source file");
        path
    }
}
