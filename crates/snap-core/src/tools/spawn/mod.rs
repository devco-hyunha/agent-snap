//! 셸 스폰 OS 분기 골격. 구현 본문은 `unix.rs`·`windows.rs`·`job.rs`·`group.rs`에만 둠.
//! `mod.rs`는 OS별 파일 선언과 재수출 한 줄만 맡는 분리 골격.

pub(crate) mod background;
pub(crate) mod error;
mod pipe;
pub(crate) mod report;
pub(crate) mod wait;

#[cfg(windows)]
mod job;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use job::Job as Tree;
#[cfg(windows)]
pub(crate) use windows::spawn_command;

#[cfg(unix)]
mod group;
#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub(crate) use group::ProcessGroup as Tree;
#[cfg(unix)]
pub(crate) use unix::spawn_command;

mod spawned;
pub(crate) use spawned::Spawned;

pub(crate) use report::PipedStreams;
pub(crate) use wait::collect_output;
