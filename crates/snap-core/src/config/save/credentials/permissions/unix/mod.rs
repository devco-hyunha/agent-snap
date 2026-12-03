//! Linux 자격 파일 모드. 타입과 로직을 파일로 나눔.

mod kept;
mod ops;

pub(crate) use ops::capture_existing;
pub(crate) use ops::restore_existing;
pub(crate) use ops::restrict_new_credentials;
