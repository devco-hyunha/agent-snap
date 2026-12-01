//! 파일 도구 시험 재료. 공용 재료에 파일 읽기 창구만 얹음.

pub use crate::approver::approver;
pub use crate::shared::Workspace;
pub use crate::shared::config;
pub use crate::shared::context_of;

impl Workspace {
    /// 작업 폴더 안 파일 내용 읽기.
    #[allow(clippy::expect_used)]
    pub fn read_file(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir().join(name)).expect("test reads file")
    }
}
