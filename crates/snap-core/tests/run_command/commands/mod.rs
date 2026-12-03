//! `run_command` 시험 셸 명령 재료. OS별 명령은 `windows.rs`·`unix.rs`에만 둠.
//! `mod.rs`는 OS별 파일 선언과 재수출, OS 공통 명령만 맡는 분리 골격.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::FAILURE_COMMAND;
#[cfg(windows)]
pub use windows::LONG_COMMAND;
#[cfg(windows)]
pub use windows::READ_FILE_COMMAND;
#[cfg(windows)]
pub use windows::STDIN_READ_COMMAND;
#[cfg(windows)]
pub use windows::long_output_command;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::FAILURE_COMMAND;
#[cfg(unix)]
pub use unix::LONG_COMMAND;
#[cfg(unix)]
pub use unix::READ_FILE_COMMAND;
#[cfg(unix)]
pub use unix::STDIN_READ_COMMAND;
#[cfg(unix)]
pub use unix::long_output_command;

/// 잘림 시험이 반복해서 출력하는 한 줄 본문. OS 공통.
pub const LONG_LINE: &str = "0123456789";

/// 표준 출력 한 줄을 내보내는 짧은 표준 명령. OS 공통.
pub const STDOUT_COMMAND: &str = "echo stdout-line";

/// 표준 출력 한 줄을 표준 오류로 보내는 짧은 표준 명령. OS 공통.
pub const STDERR_COMMAND: &str = "echo stderr-line 1>&2";
