//! 셸 스폰 OS 분기 골격. 구현 본문은 `unix.rs`·`windows.rs`에만 둠.
//! `mod.rs`는 OS별 파일 선언과 재수출 한 줄만 맡는 분리 골격.

pub(crate) mod error;
pub(crate) mod report;
pub(crate) mod wait;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::spawn_command;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub(crate) use unix::spawn_command;

pub(crate) use report::PipedStreams;
pub(crate) use wait::collect_output;
