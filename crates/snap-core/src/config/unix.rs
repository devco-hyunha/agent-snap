//! Linux snap 설정 폴더 기준 경로 결정.
use std::env::var_os;
use std::path::Path;
use std::path::PathBuf;

use crate::config::config_dir_from_value;
use crate::consts::defaults::CONFIG_DIR_ENV_KEY;
use crate::consts::defaults::HOME_ENV_KEY;
use crate::consts::defaults::UNIX_CONFIG_HOME_DIR;
use crate::consts::defaults::XDG_CONFIG_HOME_ENV_KEY;

/// Linux에서 snap 설정 폴더 경로. `SNAP_CONFIG_DIR` 우선,
/// 없으면 `$XDG_CONFIG_HOME/snap`, 그다음 `~/.config/snap`.
pub fn config_dir() -> PathBuf {
    let base = match var_os(XDG_CONFIG_HOME_ENV_KEY) {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => {
            let home = var_os(HOME_ENV_KEY).unwrap_or_default();
            Path::new(&home).join(UNIX_CONFIG_HOME_DIR)
        }
    };
    config_dir_from_value(var_os(CONFIG_DIR_ENV_KEY).as_deref(), &base)
}
