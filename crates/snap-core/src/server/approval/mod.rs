//! 승인 요청 모듈 선언과 재수출.
//! 결정 요청→신호 변환과 대기 목록은 이 폴더가 맡고, 승인 판정 정본은 03 `tools/approval/`이 맡음.
pub mod approver;
mod approver_wait;
pub mod board;
mod board_housekeeping;
mod board_query;
mod board_types;
pub mod body;
mod body_types;
pub mod entry;
pub mod pattern_store;
pub mod rejection;
pub mod request_notice;
mod route_helpers;
pub mod routes;
pub mod session_allow;
pub mod signal;
pub mod subscriber;
pub mod types;

pub use approver::ServerApprover;
pub use board::ApprovalBoard;
pub use request_notice::ApprovalRequestHook;
pub use request_notice::ApprovalRequestNotice;
pub use routes::decision_route;
pub use routes::waiting_route;
pub use subscriber::ApprovalSubscriber;
