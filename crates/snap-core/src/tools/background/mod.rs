//! 백그라운드 전환 규칙 모듈 선언과 재수출.
//! 상태 전이·실행 경로는 이 밖의 파일이 맡고, 여기서는 재수출만 함.

pub mod check;
pub mod clock;
pub mod list;
pub mod probe;
pub mod reading;
pub mod result;
pub mod state;
pub mod tick;
pub mod wake;

mod decision;

pub use decision::BackgroundRequest;
pub use list::BackgroundList;
pub use state::BackgroundEntry;
pub use state::BackgroundState;
pub use state::TransitionReason;
