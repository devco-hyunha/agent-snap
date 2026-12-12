//! `snap.jsonc`와 설정 폴더 경로를 만듦.

use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

use crate::consts::defaults::CONFIG_DIR_ENV_KEY;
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

/// `SNAP_CONFIG_DIR` 값이 있으면 그 경로, 없으면 `config_dir_in(base)`. 결정 70 우선순위.
/// 빈 값은 설정되지 않은 것과 같이 기본 경로로 되돌아감.
pub fn config_dir_from_value(value: Option<&OsStr>, base: &Path) -> PathBuf {
    match value {
        Some(text) if !text.is_empty() => PathBuf::from(text),
        _ => config_dir_in(base),
    }
}

/// 환경 변수를 읽고 `config_dir_from_value`로 우선순위를 정함.
pub fn config_dir_from_env(base: &Path) -> PathBuf {
    config_dir_from_value(std::env::var_os(CONFIG_DIR_ENV_KEY).as_deref(), base)
}
