//! 승인 요청 모듈 선언과 재수출.
//! 결정 요청→신호 변환과 대기 목록은 이 폴더가 맡고, 승인 판정 정본은 03 `tools/approval/`이 맡음.
pub mod approver;
pub mod board;
pub mod body;
pub mod entry;
pub mod rejection;
pub mod request_notice;
pub mod routes;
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
