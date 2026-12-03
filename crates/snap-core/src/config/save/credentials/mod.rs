//! 자격 파일 저장 연산. 읽기·검사·선택·연산·권한을 파일로 나눔.
mod check;
mod ops;
mod permissions;
mod read;
mod select;
mod write;

pub use ops::add_key;
pub(crate) use ops::prepare_remove_key;
pub(crate) use ops::prepare_rename_key;
pub use ops::remove_key;
pub use ops::rename_key;
pub use ops::update_key;
pub(crate) use write::write_credentials_atomic;

#[cfg(windows)]
pub use permissions::set_force_acl_assemble_fail;
