//! 세션 라우트 왕복·거부 시험 공용 재료. 임시 작업 폴더와 턴 기록만 둠.

use std::path::PathBuf;

use snap_core::session::StoredTurn;

/// 시험용 임시 작업 폴더. 드롭으로 지워짐.
pub struct Workspace {
    /// 임시 폴더를 들고 있는 값.
    #[allow(dead_code)]
    _temp: tempfile::TempDir,

    /// 작업 폴더 경로.
    dir: PathBuf,
}

/// 세션 라우트 시험용 임시 작업 폴더를 만듦.
#[allow(clippy::expect_used)]
pub fn workspace() -> Workspace {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let dir = temp.path().to_path_buf();
    Workspace { _temp: temp, dir }
}

impl Workspace {
    /// 작업 폴더 경로.
    pub fn dir(&self) -> &std::path::Path {
        &self.dir
    }
}

/// 턴 기록 확인용 재료. 지정한 값으로 한 턴을 만듦.
pub fn turn(index: u64, input: &str, output: &str) -> StoredTurn {
    StoredTurn {
        index,
        started_at: 100 + index * 10,
        ended_at: 100 + index * 10 + 5,
        input: input.to_owned(),
        output: output.to_owned(),
        completion_tokens: 20,
        prompt_tokens: 30,
        cached_tokens: 0,
        tokens_estimated: true,
        model: "test-model".to_owned(),
    }
}
