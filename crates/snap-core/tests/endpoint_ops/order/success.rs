//! 성공 왕복 시험. 연동된 이름 변경이 두 파일의 키를 함께 바꿈.

use snap_core::config::find_api_key;
use snap_core::config::read_credentials;
use snap_core::config::save::rename_endpoint;

use crate::materials::TWO_ENDPOINTS;
use crate::materials::TWO_KEYS;
use crate::materials::write_config;

#[test]
fn linked_rename_still_updates_both_on_success() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_config(base.path(), TWO_ENDPOINTS);
    std::fs::write(config_dir.join("credentials.jsonc"), TWO_KEYS)
        .expect("test writes credentials");

    rename_endpoint(&config_dir, "local", "home").expect("test renames endpoint");

    let keys = read_credentials(&config_dir).expect("test reads keys");
    assert!(find_api_key(&keys, "home").is_some());
    assert!(find_api_key(&keys, "local").is_none());
}
