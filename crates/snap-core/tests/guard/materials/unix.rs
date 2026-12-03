//! 유닉스 심볼릭 링크 만들기.

use std::path::Path;
use std::path::PathBuf;

/// 파일 심볼릭 링크 만들기. 링크 권한이 없으면 없음.
pub fn make_symlink(target: &Path, link: &Path) -> Option<PathBuf> {
    std::os::unix::fs::symlink(target, link)
        .map(|()| link.to_path_buf())
        .ok()
}

/// 폴더 심볼릭 링크 만들기. 링크 권한이 없으면 없음.
pub fn make_symlink_dir(target: &Path, link: &Path) -> Option<PathBuf> {
    std::os::unix::fs::symlink(target, link)
        .map(|()| link.to_path_buf())
        .ok()
}
