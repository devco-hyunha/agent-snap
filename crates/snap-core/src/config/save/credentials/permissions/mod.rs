//! 자격 파일 권한. OS별 새 좁히기·기존 보존만 재수출.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::capture_existing;
#[cfg(windows)]
pub(crate) use windows::restore_existing;
#[cfg(windows)]
pub(crate) use windows::restrict_new_credentials;
#[cfg(windows)]
pub use windows::set_force_acl_assemble_fail;

#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(all(unix, not(windows)))]
pub(crate) use unix::capture_existing;
#[cfg(all(unix, not(windows)))]
pub(crate) use unix::restore_existing;
#[cfg(all(unix, not(windows)))]
pub(crate) use unix::restrict_new_credentials;
