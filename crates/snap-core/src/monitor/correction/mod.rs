//! 교정 배선 묶음. 이벤트·이벤트 만들기 `events`·제한 표시 `limit`·
//! 재요청 재조립 `reissue`·재요청 감싼기 `retry`·배선 감시체 `wiring`이 맡음.

pub mod events;
pub mod limit;
pub mod reissue;
pub mod retry;
pub mod wiring;

pub use events::BreakFlagHandle;
pub use events::CorrectionEvent;
pub use events::CorrectionHandler;
pub use events::correction_event;
pub use limit::BreakFlag;
pub use limit::LimitExceededFlag;
pub use reissue::ReissueRequest;
pub use reissue::reissue_request;
pub use retry::CorrectionRetryClient;
pub use wiring::CorrectionWiring;
pub use wiring::EventSinkHandle;
