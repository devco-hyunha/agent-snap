//! 접근목록 조립 실패 시 새 자격 쓰기 거부 시험.

#[cfg(windows)]
use snap_core::config::save::add_key;
#[cfg(windows)]
use snap_core::config::save::set_force_acl_assemble_fail;
#[cfg(windows)]
use snap_core::locale::save::CREDENTIALS_ACL_ASSEMBLE_FAILED;

#[cfg(windows)]
#[test]
fn acl_assemble_failure_rejects_new_credentials_write() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = base.path().join("snap");
    set_force_acl_assemble_fail(true);

    let error = add_key(&config_dir, "local", "local-value")
        .expect_err("test expects acl assemble rejection");

    set_force_acl_assemble_fail(false);

    let message = error.to_string();
    assert!(
        message.contains(CREDENTIALS_ACL_ASSEMBLE_FAILED.as_str()),
        "error must name acl assemble failure: {message}"
    );
    assert!(
        !config_dir.join("credentials.jsonc").exists(),
        "failed create must leave no credentials file"
    );
}
