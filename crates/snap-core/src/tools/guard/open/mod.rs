//! 파일 열기 창구 선언과 재수출.
//! OS 고유 본문은 `unix.rs`·`windows.rs`에만 둠.

mod link;
mod path;
mod types;
mod verify;

#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(all(unix, not(windows)))]
use unix::canonicalize_path;
#[cfg(all(unix, not(windows)))]
use unix::names_match;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::canonicalize_path;
#[cfg(windows)]
use windows::names_match;

pub use types::OpenDenied;
pub(crate) use types::OpenPath;
pub use verify::verify_opened_location;
