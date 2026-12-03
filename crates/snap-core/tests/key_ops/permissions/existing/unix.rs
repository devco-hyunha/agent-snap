//! Linux 기존 자격 파일 모드 보존 시험.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;

use snap_core::config::save::add_key;

#[test]
fn existing_credentials_permissions_stay() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = base.path().join("snap");
    std::fs::create_dir_all(&config_dir).expect("test creates config folder");
    let path = config_dir.join("credentials.jsonc");
    std::fs::write(
        &path,
        "{\n  \"api_keys\": {\n    \"local\": \"old\"\n  }\n}",
    )
    .expect("test writes credentials");

    let wide = Permissions::from_mode(0o644);
    std::fs::set_permissions(&path, wide).expect("test widens mode");

    add_key(&config_dir, "studio", "studio-value").expect("test adds key to existing file");

    let mode = std::fs::metadata(&path)
        .expect("test reads metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o644, "existing file mode must stay");
}
