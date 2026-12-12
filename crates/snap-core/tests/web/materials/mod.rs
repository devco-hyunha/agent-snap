//! 웹 도구 시험 재료. 읽기 시험 재료는 `setup`, 쓰기 시험 재료는 `write_setup`이 맡음.
//! 읽기·쓰기가 함께 쓰는 설정·임시 폴더는 `setup`에 두므로 쓰기 쪽은 `setup`에서 가져옴.
//! 검색 백엔드 설정 재료는 `search_setup`이 맡음.

mod search_setup;
pub use search_setup::search_config;

mod setup;
pub use setup::Workspace;
pub use setup::config;

mod write_setup;
pub use write_setup::write_call;
pub use write_setup::write_context_with_approver;
pub use write_setup::write_registry;
