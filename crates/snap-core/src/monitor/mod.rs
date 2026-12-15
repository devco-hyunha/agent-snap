//! 감시 모듈. 감시 트레이트·감지 결과 타입·감시 태스크 배선을 선언한다.

mod detect;
mod task;
mod r#trait;

pub use detect::Detection;
pub use detect::DetectionCategory;
pub use detect::DetectionHit;
pub use detect::DetectionSignal;
pub use task::MonitorFeed;
pub use task::MonitorWire;
pub use r#trait::Monitor;
