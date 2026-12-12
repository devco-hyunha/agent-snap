//! 점검 경로 시험 셸 명령 재료. OS별 명령은 `windows.rs`·`unix.rs`에만 두고,
//! 이 파일은 OS별 파일 선언과 재수출, OS 공통 상수만 맡는 분리 골격.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::LONG_COMMAND;
#[cfg(windows)]
pub use windows::SHORT_COMMAND;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::LONG_COMMAND;
#[cfg(unix)]
pub use unix::SHORT_COMMAND;
