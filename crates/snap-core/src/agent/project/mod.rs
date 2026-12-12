//! AGENTS.md 규칙 파일 모듈 선언과 재수출.
mod assemble;
mod gather;
mod hierarchy;
mod read;
mod types;

pub use assemble::assemble_rules;
pub use assemble::over_limit_notice;
pub use gather::gather_project_rules;
pub use hierarchy::LayerRead;
pub use hierarchy::LayeredRules;
pub use read::read_project_rules;
pub use types::ProjectRulesRead;
