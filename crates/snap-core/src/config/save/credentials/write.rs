//! 자격 파일 원자 저장. 새 파일은 권한을 좁히고, 기존 파일 권한은 그대로 둠.

use std::path::Path;

use crate::config::save::credentials::permissions::capture_existing;
use crate::config::save::credentials::permissions::restore_existing;
use crate::config::save::credentials::permissions::restrict_new_credentials;
use crate::config::save::error::ConfigSaveError;
use crate::jsonc::write_text_atomic;

/// 자격 파일을 원자 저장함.
/// 새 파일이면 권한을 좁히고, 기존이면 저장 전 권한을 되돌림.
pub(crate) fn write_credentials_atomic(path: &Path, text: &str) -> Result<(), ConfigSaveError> {
    let is_new = !path.exists();
    let kept = if is_new {
        None
    } else {
        Some(capture_existing(path)?)
    };
    write_text_atomic(path, text).map_err(|error| ConfigSaveError::Save(Box::new(error)))?;
    if is_new {
        if let Err(error) = restrict_new_credentials(path) {
            let _ = std::fs::remove_file(path);
            return Err(error);
        }
        return Ok(());
    }
    if let Some(kept) = kept {
        restore_existing(path, kept)?;
    }
    Ok(())
}
