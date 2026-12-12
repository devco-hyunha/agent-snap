//! 등록 참여 경로의 임시 폴더·설정 재료. 등록 시나리오 시험만 씀.

use snap_core::config::Config;
use snap_core::config::config_dir_in;
use snap_core::config::config_from_str;
use snap_core::tools::background::BackgroundList;

/// 빈 설정. 검증 규칙을 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn test_config() -> Config {
    config_from_str("{}", std::path::Path::new("snap.jsonc")).expect("test config parses")
}

/// 시험용 임시 폴더. 작업 폴더·설정 폴더·백그라운드 목록을 함께 들고 있음.
pub struct TestWorkspace {
    /// 임시 폴더를 들고 있는 값. 드롭으로 지워짐.
    _temp: tempfile::TempDir,

    /// 도구 실행에 쓰는 작업 폴더 경로.
    pub dir: std::path::PathBuf,

    /// 도구 실행에 주입하는 사용자 설정 폴더 경로.
    pub config_dir: std::path::PathBuf,

    /// 컨텍스트에 주입하는 백그라운드 목록.
    pub background: BackgroundList,
}

impl TestWorkspace {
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
