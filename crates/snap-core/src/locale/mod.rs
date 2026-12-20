//! 로케일 모듈. 언어별 문구를 키 목록으로 묶음.
pub mod en;
pub mod ko;

// 아래 재수출이 고르는 언어가 문구의 정본. 다른 언어로 바꾸면 전체 문구가 바뀜.
pub use ko::agent;
pub use ko::approval;
pub use ko::ask_user;
pub use ko::chat;
pub use ko::checkpoint;
pub use ko::compact;
pub use ko::config;
pub use ko::credentials;
pub use ko::execute;
pub use ko::file;
pub use ko::guard;
pub use ko::hooks;
pub use ko::instruction_index;
pub use ko::interactive;
pub use ko::jsonc;
pub use ko::mcp;
pub use ko::memory;
pub use ko::model_switch;
pub use ko::models;
pub use ko::monitor;
pub use ko::plan_mode;
pub use ko::run;
pub use ko::save;
pub use ko::search;
pub use ko::selection;
pub use ko::server;
pub use ko::session;
pub use ko::sse;
pub use ko::symbol;
pub use ko::tools;
pub use ko::transport;
pub use ko::validate;
pub use ko::web;
