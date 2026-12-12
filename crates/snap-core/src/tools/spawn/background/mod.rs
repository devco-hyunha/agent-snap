//! 유닉스 백그라운드 전환 OS 분기 골격.
//! 시그널 파일과 감시 스레드 파일 선언만 맡고, 구현 본문은 두 파일에만 둠.

#[cfg(unix)]
mod pdeath;
#[cfg(unix)]
pub(crate) use pdeath::pre_exec;
#[cfg(unix)]
pub(crate) mod watcher;
