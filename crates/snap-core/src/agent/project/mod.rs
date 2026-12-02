//! AGENTS.md 규칙 파일 모듈 선언과 재수출.
mod read;
mod types;

pub use read::read_project_rules;
pub use types::ProjectRulesRead;
