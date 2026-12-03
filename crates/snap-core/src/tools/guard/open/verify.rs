//! 연 파일이 요구한 자리의 일반 파일로 실재하는지 확인.

use std::fs::File;
use std::path::Path;

#[cfg(all(unix, not(windows)))]
use super::unix::opened_location_matches;

#[cfg(windows)]
use super::windows::opened_location_matches;

use super::types::OpenDenied;

/// 연 파일이 요구한 자리의 일반 파일로 실재하는지 확인.
pub fn verify_opened_location(opened: &File, target: &Path) -> Result<(), OpenDenied> {
    let (Some(opened_meta), Some(target_meta)) = (
        opened.metadata().ok(),
        std::fs::symlink_metadata(target).ok(),
    ) else {
        return Err(OpenDenied);
    };
    if target_meta.is_symlink() || opened_meta.is_symlink() || !opened_meta.is_file() {
        return Err(OpenDenied);
    }
    if !opened_location_matches(opened, target, &opened_meta, &target_meta) {
        return Err(OpenDenied);
    }
    Ok(())
}
