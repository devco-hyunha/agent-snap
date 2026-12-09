//! 심볼 도구 시험 재료. 임시 작업 폴더 조립은 `setup`, 도구 등록 목록은 `registry`,
//! 쓰기 도구 승인 경로를 타는 재료는 `write_setup`이 맡음.

mod registry;
pub use registry::symbol_registry;

mod setup;
pub use setup::Workspace;
pub use setup::config;

mod write_setup;
pub use write_setup::write_call;
pub use write_setup::write_symbol_registry;
