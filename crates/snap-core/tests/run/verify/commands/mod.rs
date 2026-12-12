//! 검증 명령 시험 셸 명령. OS 공통인 짧은 표준 명령만 두고, OS별 명령은 별도 파일이 맡음.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::FAILURE_COMMAND;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::FAILURE_COMMAND;

/// 성공(종료 코드 0)으로 나가고 한 줄을 출력하는 명령. OS 공통.
pub const SUCCESS_COMMAND: &str = "echo verify-ok";
