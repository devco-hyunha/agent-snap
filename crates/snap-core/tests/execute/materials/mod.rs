//! `execute` 시험 재료 골격. 선언만 재수출.
//! 스크립트 실행 호출은 `calls.rs`, 설정·폴더 조립은 `setup.rs`가 맡음.

mod calls;
mod setup;

pub use calls::run;
pub use calls::run_with_limits;
pub use calls::run_with_timeout;
pub use setup::ApproveAll;
pub use setup::Kit;
pub use setup::config;
pub use setup::config_with;
pub use setup::working_dir_with_file;
