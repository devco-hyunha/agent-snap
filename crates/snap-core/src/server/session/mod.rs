//! 세션 라우트 모듈 선언과 재수출.
//! 지목·이어 가기를 HTTP 신호로 노출하는 층만 두고, 세션 동작 정본은 코어 `session` 모듈.
pub mod body;
pub mod guard;
pub mod interrupt_board;
pub mod interrupt_reject;
pub mod interrupt_types;
pub mod live_wiring;
pub mod queue_board;
pub mod queue_body;
pub mod queue_reject;
pub mod queue_types;
pub mod queued_prompt;
pub mod rejection;
pub mod routes;
pub mod routes_interrupt;
pub mod routes_queue;
pub mod turn_body;
pub mod turn_run;
pub mod types;

pub use interrupt_board::InterruptBoard;
pub use queue_board::QueueBoard;
pub use routes::continue_route;
pub use routes::create_session_route;
pub use routes::session_route;
pub use routes::turn_route;
pub use routes_interrupt::interrupt_route;
pub use routes_queue::queue_route;
pub use types::RouteBody;
pub use types::RouteOutcome;
pub use types::RouterContext;
pub use types::TurnRouteMaterials;
