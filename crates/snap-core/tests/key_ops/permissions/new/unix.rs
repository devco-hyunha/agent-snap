//! Linux 새 자격 파일 모드 시험. 소유자 읽기·쓰기만.

use std::os::unix::fs::PermissionsExt;

use snap_core::config::save::add_key;

#[test]
fn new_credentials_file_is_owner_only() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = base.path().join("snap");

    add_key(&config_dir, "local", "local-value").expect("test adds key to missing file");

    let path = config_dir.join("credentials.jsonc");
    assert!(path.is_file(), "credentials file must exist");

    let mode = std::fs::metadata(&path)
        .expect("test reads metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600, "linux credentials mode must be 0o600");
}
