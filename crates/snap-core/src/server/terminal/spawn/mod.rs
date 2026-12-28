//! PTY 생성 직후 OS별 처리. 유닉스는 별도 처리가 없고, 윈도우만 ConPTY 출력을 풀 커서 보고를 보냄.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::send_spawn_report;
#[cfg(windows)]
pub use windows::send_spawn_report;
