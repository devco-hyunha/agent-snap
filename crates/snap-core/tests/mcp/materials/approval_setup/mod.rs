//! 승인 경로 시험 재료. 임시 폴더·설정 파싱·가짜 쓰기 도구를 한곳에 모음.

pub mod setup;

mod tool_setup;
pub use tool_setup::registry_with;

pub use setup::Workspace;
pub use setup::config;
pub use setup::context_with_approver;
