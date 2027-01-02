//! 부분 실패 시험. 자격 저장 뒤 설정 저장이 실패하면 부분 상태를 표시함.

use snap_core::config::save::replace_credentials_then_config;
use snap_core::locale::save::CONFIG_SAVE_PARTIAL_AFTER_CREDENTIALS;

use crate::materials::TWO_KEYS;

#[test]
fn config_replace_failure_after_credentials_is_partial() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let folder = base.path();
    let credentials = folder.join("credentials.jsonc");
    let config = folder.join("snap.jsonc");
    std::fs::write(&credentials, TWO_KEYS).expect("test writes credentials");
    std::fs::create_dir(&config).expect("test blocks config replace with folder");

    let error = replace_credentials_then_config(
        Some((
            &credentials,
            "{\n  \"api_keys\": {\n    \"home\": \"local-value\"\n  }\n}",
        )),
        (&config, "{ \"language\": \"ko\" }"),
    )
    .expect_err("test expects partial failure");

    let message = error.to_string();
    assert!(
        message.contains(CONFIG_SAVE_PARTIAL_AFTER_CREDENTIALS.as_str()),
        "error must mark partial failure: {message}"
    );
    let saved = std::fs::read_to_string(&credentials).expect("test reads credentials");
    assert!(
        saved.contains("home"),
        "credentials must already be updated"
    );
}
