//! `run_command` 시험 재료 골격. 승인자 재료와 폴더·설정·컨텍스트 재료를 선언만 재수출.
//! 승인자 재료는 `approver.rs`, 폴더·설정·컨텍스트 재료는 `setup.rs`가 맡음.
//! `AllowAll`은 `setup.rs`가 직접 쓰는 동기 승인자라 이 묶음 바깥으로 내보내지 않음.
mod approver;
mod setup;

pub use approver::AlwaysApprove;
pub use approver::AlwaysReject;
pub use approver::NoReply;
pub use approver::RecordingApprover;
pub use setup::Workspace;
pub use setup::command_call;
pub use setup::command_registry;
pub use setup::config;
pub use setup::config_with_deadlines;
pub use setup::context_with_approver;
pub use setup::context_with_approver_and_cancel;
pub use setup::context_without_approver;
