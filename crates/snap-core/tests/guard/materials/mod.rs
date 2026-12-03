//! 경로 경계·차단 시험 재료 골격. 선언·재수출만 둠.
//! 심볼릭 링크 만들기는 OS별 파일(`windows.rs`·`unix.rs`)에만 둠.
//! 심볼릭 링크 창구 본문은 `workspace.rs`에만 둠.

pub use crate::approver::approver;
pub use crate::shared::Workspace;
pub use crate::shared::config;
pub use crate::shared::context_of;

#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(windows)]
mod windows;

mod workspace;

#[cfg(all(unix, not(windows)))]
pub use unix::make_symlink;
#[cfg(all(unix, not(windows)))]
pub use unix::make_symlink_dir;
#[cfg(windows)]
pub use windows::make_symlink;
#[cfg(windows)]
pub use windows::make_symlink_dir;
