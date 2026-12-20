//! 세션 라우트 모듈 선언과 재수출.
//! 지목·이어 가기를 HTTP 신호로 노출하는 층만 두고, 세션 동작 정본은 코어 `session` 모듈.
pub mod body;
pub mod guard;
pub mod rejection;
pub mod routes;
pub mod types;

pub use routes::continue_route;
pub use routes::session_route;
pub use types::RouteBody;
pub use types::RouteOutcome;
pub use types::RouterContext;
