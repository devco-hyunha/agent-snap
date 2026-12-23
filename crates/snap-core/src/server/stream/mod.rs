//! 스트리밍 표시 SSE 모듈 선언과 재수출.
//! 델타→이벤트 변환과 종료·오류 신호는 이 폴더가 맡고, 델타 복원 정본은 02 `llm/`이 맡음.
//! 실시간 세션 스트림(이벤트 5종·세션 커서)은 `live_` 접두 파일이 맡음.
pub mod format;
pub mod live_board;
pub mod live_contract;
pub mod live_cursor;
pub mod live_format;
pub mod live_header;
pub mod live_routes;
pub mod live_watcher;
pub mod routes;
pub mod state;
pub mod types;

pub use live_board::LiveBoard;
pub use live_contract::AFTER_FIELD;
pub use live_contract::LiveEvent;
pub use live_contract::name_of;
pub use live_routes::live_stream_route;
pub use routes::stream_route;
pub use state::StreamState;
pub use types::Signal;
pub use types::SignalError;
pub use types::StreamContext;
pub use types::StreamOutcome;
