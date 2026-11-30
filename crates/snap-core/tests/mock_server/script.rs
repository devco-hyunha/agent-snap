//! 응답 스크립트. 규격 타입과 생성 창구.
//! `tests/client/main.rs`가 경로나열로 읽으므로 자식 경로를 명시함.

#[path = "script/build.rs"]
mod build;
#[path = "script/spec.rs"]
mod spec;

#[allow(unused_imports)]
pub use build::ABORT_GAP;
#[allow(unused_imports)]
pub use spec::HeaderMode;
pub use spec::MockScript;
pub use spec::StreamStep;
pub use spec::StreamStop;
