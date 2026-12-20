//! 웹 도구 시험 재료. 읽기 시험 재료는 `setup`, 쓰기 시험 재료는 `write_setup`, 검색 백엔드 설정은 `search_setup`이 맡음.

mod search_setup;
pub use search_setup::search_config;

mod setup;
pub use setup::Workspace;
pub use setup::config;

mod write_setup;
pub use write_setup::write_call;
pub use write_setup::write_context_with_approver;
pub use write_setup::write_registry;
