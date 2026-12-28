//! 대화형 터미널 승인자 모듈 선언과 재수출.

mod choice;
mod prompt;
mod terminal;

#[cfg_attr(test, allow(unused_imports))]
pub use choice::ApprovalChoice;
#[cfg_attr(test, allow(unused_imports))]
pub use prompt::parse_approval_choice;
pub use terminal::TerminalApprover;
