//! 스트리밍 표시 SSE 모듈 선언과 재수출.
//! 델타→이벤트 변환과 종료·오류 신호는 이 폴더가 맡고, 델타 복원 정본은 02 `llm/`이 맡음.
pub mod format;
pub mod routes;
pub mod state;
pub mod types;

pub use routes::stream_route;
pub use state::StreamState;
pub use types::Signal;
pub use types::SignalError;
pub use types::StreamContext;
pub use types::StreamOutcome;
