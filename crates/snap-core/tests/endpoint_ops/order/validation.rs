//! 검증 거부 시험. 중복 이름 거부가 두 파일을 건드리지 않음.

use snap_core::config::save::rename_endpoint;

use crate::materials::TWO_ENDPOINTS;
use crate::materials::TWO_KEYS;
use crate::materials::write_config;

#[test]
fn validation_failure_keeps_both_files() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_config(base.path(), TWO_ENDPOINTS);
    std::fs::write(config_dir.join("credentials.jsonc"), TWO_KEYS)
        .expect("test writes credentials");
    let original_config =
        std::fs::read_to_string(config_dir.join("snap.jsonc")).expect("test reads config");
    let original_credentials = std::fs::read_to_string(config_dir.join("credentials.jsonc"))
        .expect("test reads credentials");

    let error = rename_endpoint(&config_dir, "local", "studio")
        .expect_err("test expects duplicate-name rejection");

    let saved_config =
        std::fs::read_to_string(config_dir.join("snap.jsonc")).expect("test reads config");
    let saved_credentials = std::fs::read_to_string(config_dir.join("credentials.jsonc"))
        .expect("test reads credentials");
    assert_eq!(saved_config, original_config);
    assert_eq!(saved_credentials, original_credentials);
    assert!(
        error.to_string().contains("이름") || error.to_string().to_lowercase().contains("name"),
        "error must mention duplicate name: {error}"
    );
}
