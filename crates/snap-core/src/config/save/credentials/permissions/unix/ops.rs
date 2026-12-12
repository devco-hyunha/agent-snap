//! Linux 자격 파일 모드 로직. 새 파일은 0o600, 기존은 저장 전 모드를 되돌림.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::config::save::error::ConfigSaveError;

use super::kept::KeptAccess;

/// 새 자격 파일 모드를 소유자 읽기·쓰기만으로 좁힘.
pub(crate) fn restrict_new_credentials(path: &Path) -> Result<(), ConfigSaveError> {
    let permissions = Permissions::from_mode(0o600);
    std::fs::set_permissions(path, permissions).map_err(|e| {
        ConfigSaveError::CredentialsPermission {
            path: path.display().to_string(),
            detail: format!("set_permissions failed: {e}"),
        }
    })
}

/// 기존 자격 파일 모드를 저장함.
pub(crate) fn capture_existing(path: &Path) -> Result<KeptAccess, ConfigSaveError> {
    let permissions = std::fs::metadata(path)
        .map_err(|e| ConfigSaveError::CredentialsPermission {
            path: path.display().to_string(),
            detail: format!("metadata failed: {e}"),
        })?
        .permissions();
    Ok(KeptAccess(permissions))
}

/// 저장해 둔 모드를 자격 파일에 되돌림.
pub(crate) fn restore_existing(path: &Path, kept: KeptAccess) -> Result<(), ConfigSaveError> {
    std::fs::set_permissions(path, kept.0).map_err(|e| ConfigSaveError::CredentialsPermission {
        path: path.display().to_string(),
        detail: format!("set_permissions failed: {e}"),
    })
}
