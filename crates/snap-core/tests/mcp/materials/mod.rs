//! MCP 시험 재료 선언. 레거시 서버 중계 재료는 `server_command`,
//! 승인 경로 재료(임시 폴더·가짜 도구)는 `approval_setup`,
//! 등록 경로 재료(임시 폴더·설정)는 `register_setup`이 맡음.
mod approval_setup;
pub(crate) mod register_setup;
mod server_command;

pub(crate) use approval_setup::Workspace;
pub(crate) use approval_setup::config;
pub(crate) use approval_setup::context_with_approver;
pub(crate) use approval_setup::registry_with;
pub(crate) use server_command::legacy_server_command;
