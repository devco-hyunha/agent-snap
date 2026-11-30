//! snap 설정 폴더 경로 시험 묶음. 공통과 OS별을 파일로 나눔.
#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(windows)]
mod windows;

use std::path::Path;
use std::path::PathBuf;

use snap_core::config::config_dir_in;

#[test]
fn injected_base_yields_snap_folder_under_base() {
    let base = Path::new("base-dir");

    let got = config_dir_in(base);

    assert_eq!(got, PathBuf::from("base-dir/snap"));
}
