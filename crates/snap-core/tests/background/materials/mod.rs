//! 점검 경로 시험 재료 묶음 골격. 시계·설정·판 조립은 파일별로 나눠 선언만 재수출.
//! 승인자 재료는 다른 시험 묶음과 같은 `../common/approver.rs` 정본을 경로나열로 씀.

mod clock;
mod config;
mod setup;

pub use clock::FixedClock;
pub use clock::START;
pub use config::config_for_full_cycle;
pub use config::config_with_wake_interval;
pub use setup::CheckWorkspace;
