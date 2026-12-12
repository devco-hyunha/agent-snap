//! Windows 자격 파일 접근목록. 새 좁히기와 기존 보존을 파일로 나눔.

mod detail;
mod kept;
mod preserve;
mod restrict;

pub(crate) use preserve::capture_existing;
pub(crate) use preserve::restore_existing;
pub(crate) use restrict::restrict_new_credentials;
pub use restrict::set_force_acl_assemble_fail;
