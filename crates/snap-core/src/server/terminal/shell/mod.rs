//! OS별 기본 쉘 고르기. 유닉스는 환경 변수를 읽고, 윈도우는 PowerShell을 씀.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::default_shell;
#[cfg(windows)]
pub use windows::default_shell;
