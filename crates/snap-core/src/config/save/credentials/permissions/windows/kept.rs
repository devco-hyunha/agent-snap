//! Windows 기존 자격 파일 접근목록 백업 타입.

use std::path::PathBuf;

/// 기존 자격 파일 접근목록 백업. 복원 뒤 임시 파일을 지움.
pub(crate) struct KeptAccess {
    /// 저장한 SDDL 임시 파일.
    pub(crate) sddl_path: PathBuf,
}

impl Drop for KeptAccess {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.sddl_path);
    }
}
