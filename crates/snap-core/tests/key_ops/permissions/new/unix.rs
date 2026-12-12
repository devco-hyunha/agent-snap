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

/// 새 자격 쓰기 거부 시험. `snap` 자리를 일반 파일이 막으면 쓰기 실패 후 자격 파일 미잔존 확인.
/// Windows의 조립 거부 시험과 같은 책임을 Linux에서 확인함.
#[test]
fn new_credentials_write_failure_leaves_no_file() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = base.path().join("snap");
    std::fs::write(&config_dir, "block").expect("test blocks config folder path");

    let result = add_key(&config_dir, "local", "local-value");

    assert!(result.is_err(), "writing into a blocked path must fail");
    assert!(
        !config_dir.join("credentials.jsonc").exists(),
        "failed create must leave no credentials file"
    );
}
