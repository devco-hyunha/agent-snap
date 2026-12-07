//! 로케일 모듈. 언어별 문구를 키 목록으로 묶음.
pub mod en;
pub mod ko;

// 언어 전환 지점. 도메인별 재수출 줄의 ko를 en으로 바꾸면 문구가 바뀜.
pub use ko::agent;
pub use ko::approval;
pub use ko::ask_user;
pub use ko::checkpoint;
pub use ko::config;
pub use ko::credentials;
pub use ko::execute;
pub use ko::file;
pub use ko::guard;
pub use ko::jsonc;
pub use ko::models;
pub use ko::plan_mode;
pub use ko::run;
pub use ko::save;
pub use ko::search;
pub use ko::selection;
pub use ko::sse;
pub use ko::tools;
pub use ko::transport;
pub use ko::validate;
pub use ko::web;
