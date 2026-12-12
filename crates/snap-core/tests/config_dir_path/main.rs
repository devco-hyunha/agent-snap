//! snap 설정 폴더 경로 시험 묶음. 우선순위와 공통 경로를 담고, OS별은 파일로 나눔.
#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(windows)]
mod windows;

use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

use snap_core::config::config_dir_from_value;
use snap_core::config::config_dir_in;

#[test]
fn injected_base_yields_snap_folder_under_base() {
    let base = Path::new("base-dir");

    let got = config_dir_in(base);

    assert_eq!(got, PathBuf::from("base-dir/snap"));
}

#[test]
fn env_value_overrides_base_folder() {
    let got = config_dir_from_value(Some(OsStr::new("env-dir")), Path::new("base-dir"));

    assert_eq!(got, PathBuf::from("env-dir"));
}

#[test]
fn missing_env_value_falls_back_to_base() {
    let got = config_dir_from_value(None, Path::new("base-dir"));

    assert_eq!(got, PathBuf::from("base-dir/snap"));
}

#[test]
fn empty_env_value_falls_back_to_base() {
    let got = config_dir_from_value(Some(OsStr::new("")), Path::new("base-dir"));

    assert_eq!(got, PathBuf::from("base-dir/snap"));
}
