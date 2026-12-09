//! 심볼 도구 시험 재료 조립. 임시 작업 폴더·설정 파싱·읽기 컨텍스트 조립을 맡음.
//! 쓰기 컨텍스트와 호출 조립은 `write_setup`이 맡음.
//! 체크포인트 기록은 임시 설정 폴더 아래 그림자 저장소를 쓰므로 실제 홈에는 영향이 없음.

use std::path::Path;

use snap_core::config::Config;
use snap_core::config::config_dir_in;
use snap_core::config::config_from_str;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> Config {
    config_from_str("{}", Path::new("snap.jsonc")).expect("test config parses")
}

/// 항상 승인으로 답하는 로컬 승인자. 읽기 도구는 이 계약으로만 답함.
pub struct ApproveAlways;

impl snap_core::tools::Approver for ApproveAlways {
    fn approve(&self, _tool_name: &str, _action: &str) -> snap_core::tools::Approval {
        snap_core::tools::Approval::Approved
    }
}

/// 심볼 도구 시험용 임시 폴더. 작업 폴더·설정 폴더·백그라운드 목록을 함께 들고 있음.
pub struct Workspace {
    /// 임시 폴더를 들고 있는 값. 드롭으로 지워짐.
    pub _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로.
    pub dir: std::path::PathBuf,

    /// 도구 실행에 주입하는 사용자 설정 폴더 경로.
    pub config_dir: std::path::PathBuf,

    /// 컨텍스트에 주입하는 백그라운드 목록. 시험 동안 함께 살아 있음.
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

    /// 읽기 도구 컨텍스트를 만듦. 설정은 호출자가 넘김.
    pub fn context<'a>(&'a self, config: &'a Config) -> ToolContext<'a> {
        ToolContext::new(
            &self.dir,
            &self.config_dir,
            config,
            &ApproveAlways,
            CancellationToken::new(),
            &self.background,
        )
    }

    /// 작업 폴더 안에 파일을 만들고 경로를 돌려줌. 내용 그대로 씀.
    #[allow(clippy::expect_used)]
    pub fn file(&self, name: &str, content: &str) -> std::path::PathBuf {
        let path = self.dir.join(name);
        std::fs::write(&path, content).expect("test writes source file");
        path
    }

    /// 작업 폴더 안 파일을 읽고 문자열로 돌려줌.
    #[allow(clippy::expect_used)]
    pub fn read(&self, path: &Path) -> String {
        std::fs::read_to_string(path).expect("test reads file content")
    }
}
