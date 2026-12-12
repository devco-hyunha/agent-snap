//! 승인 게이트 선언. 승인 콜 조립(`call`)과 승인 대기(`wait`)로 나뉨.

mod call;
mod wait;

pub use call::ApprovalCall;
pub use call::ApprovalOutcome;
pub(crate) use call::approval_call;
pub use wait::await_approval;
