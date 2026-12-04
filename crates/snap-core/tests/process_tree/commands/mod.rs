//! 프로세스 트리 종료 시험 셸 명령 재료. OS별 명령은 `windows.rs`·`unix.rs`에만 둠.
//! `mod.rs`는 OS별 파일 선언과 재수출, OS 공통 상수만 맡는 분리 골격.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::child_command;
#[cfg(windows)]
pub use windows::tree_command;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::tree_command;

/// 손자가 마커로 쓰는 파일 이름. OS 공통.
pub const MARKER_FILE: &str = "tree-leak-marker.txt";
