//! `snap.jsonc`와 설정 폴더 경로를 만듦.

use std::path::Path;
use std::path::PathBuf;

use crate::consts::defaults::CONFIG_DIR_NAME;
use crate::consts::defaults::SNAP_FILE_NAME;

/// base 아래 snap 설정 폴더 경로.
pub fn config_dir_in(base: &Path) -> PathBuf {
    base.join(CONFIG_DIR_NAME)
}

/// 설정 폴더 아래 `snap.jsonc` 경로.
pub fn snap_file_in(config_dir: &Path) -> PathBuf {
    config_dir.join(SNAP_FILE_NAME)
}
