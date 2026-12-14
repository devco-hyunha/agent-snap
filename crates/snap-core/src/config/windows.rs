//! Windows snap 설정 폴더 기준 경로 결정.
use std::env::var_os;
use std::path::Path;
use std::path::PathBuf;

use crate::config::config_dir_from_value;
use crate::consts::defaults::APPDATA_ENV_KEY;
use crate::consts::defaults::CONFIG_DIR_ENV_KEY;
use crate::consts::defaults::USERPROFILE_ENV_KEY;

/// Windows에서 snap 설정 폴더 경로. `SNAP_CONFIG_DIR` 우선, 없으면 `%APPDATA%\snap`.
pub fn config_dir() -> PathBuf {
    let base = var_os(APPDATA_ENV_KEY)
        .or_else(|| var_os(USERPROFILE_ENV_KEY))
        .unwrap_or_default();
    config_dir_from_value(var_os(CONFIG_DIR_ENV_KEY).as_deref(), Path::new(&base))
}
