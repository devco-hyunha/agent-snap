//! 목록·검색 시험 재료. 공용 재료 위에 검색 창구·상수만 얹음.

use std::path::PathBuf;

pub use crate::approver::approver;
pub use crate::shared::Workspace;
pub use crate::shared::config;
pub use crate::shared::context_of;

/// 상한 시험에 쓰는 매치 줄 수. 재료 파일의 줄 수 기준을 한곳에 둠.
pub const MATCH_LINES: usize = 50;

impl Workspace {
    /// 작업 폴더에 빈 폴더를 만듦.
    #[allow(clippy::expect_used)]
    pub fn create_folder(&self, name: &str) -> PathBuf {
        let path = self.dir().join(name);
        std::fs::create_dir_all(&path).expect("test creates folder");
        path
    }
}
