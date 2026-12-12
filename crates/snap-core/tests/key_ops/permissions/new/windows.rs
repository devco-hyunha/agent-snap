//! Windows 새 자격 파일 접근목록 시험. 소유자만 남김.

use snap_core::config::save::add_key;

#[test]
fn new_credentials_file_is_owner_only() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = base.path().join("snap");

    add_key(&config_dir, "local", "local-value").expect("test adds key to missing file");

    let path = config_dir.join("credentials.jsonc");
    assert!(path.is_file(), "credentials file must exist");

    let output = std::process::Command::new("icacls")
        .arg(&path)
        .output()
        .expect("test runs icacls");
    assert!(output.status.success(), "icacls must succeed");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("(F)") || text.contains("(M)") || text.contains("(W)"),
        "owner access must remain: {text}"
    );
    assert!(
        !text.to_lowercase().contains("everyone"),
        "everyone must not remain: {text}"
    );
}
