//! 승인 관련 선언과 재수출.
mod action_type;
mod async_contract;
mod call;
mod contract;
mod gate;
mod result;

pub use action_type::ApprovalAction;
pub use async_contract::ApprovalFuture;
pub use async_contract::AsyncApprover;
pub(crate) use call::approval_of;
pub use call::command_action;
pub(crate) use call::reason_of;
pub use contract::Approver;
pub use gate::await_approval;
pub use result::Approval;
