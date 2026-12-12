//! `execute` 시험 재료 골격. 선언만 재수출.
//! 스크립트 실행 호출은 `calls.rs`, 설정·폴더 조립은 `setup.rs`,
//! 가짜 승인자는 `approver.rs`, 쓰기 판정 도구는 `writer.rs`가 맡음.

mod approver;
mod calls;
mod setup;
mod writer;

pub use approver::AlwaysApprove;
pub use approver::AlwaysReject;
pub use approver::NoReply;
pub use approver::RecordingApprover;
pub use calls::run;
pub use calls::run_with_approver;
pub use calls::run_with_approver_and_deadline;
pub use calls::run_with_limits;
pub use calls::run_with_timeout;
pub use setup::ApproveAll;
pub use setup::Kit;
pub use setup::config;
pub use setup::config_with;
pub use setup::working_dir_with_file;
pub use writer::WRITER_RAN_MARK;
pub use writer::registry_with_writer_tool;
