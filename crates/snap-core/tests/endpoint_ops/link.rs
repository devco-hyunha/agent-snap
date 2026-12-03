//! 엔드포인트 이름 변경·삭제와 자격 키 연동 시험. 임시 폴더 왕복만 둠.

use std::path::Path;
use std::path::PathBuf;

use snap_core::config::find_api_key;
use snap_core::config::read_credentials;
use snap_core::config::save::remove_endpoint;
use snap_core::config::save::rename_endpoint;

use crate::materials::write_config;

/// 자격 파일 이름.
const CREDENTIALS_FILE: &str = "credentials.jsonc";

/// 설정과 자격을 함께 놓고 설정 폴더 경로를 돌려줌.
#[allow(clippy::expect_used)]
fn write_config_and_credentials(base: &Path, config: &str, credentials: &str) -> PathBuf {
    let config_dir = write_config(base, config);
    std::fs::write(config_dir.join(CREDENTIALS_FILE), credentials)
        .expect("test writes credentials file");
    config_dir
}

/// 엔드포인트 두 개가 있는 설정 텍스트.
const TWO_ENDPOINTS: &str = "{\n  \"language\": \"ko\",\n  \"endpoints\": [\n    {\n      \"name\": \"local\",\n      \"base_url\": \"http://127.0.0.1:11434/v1\",\n      \"kind\": \"ollama\"\n    },\n    {\n      \"name\": \"studio\",\n      \"base_url\": \"http://127.0.0.1:1234/v1\",\n      \"kind\": \"lmstudio\"\n    }\n  ]\n}";

/// 키가 둘 있는 자격 파일 텍스트.
const TWO_KEYS: &str = "{\n  \"api_keys\": {\n    \"local\": \"local-value\",\n    \"studio\": \"studio-value\"\n  }\n}";

#[test]
fn rename_changes_endpoint_and_credentials_key() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_config_and_credentials(base.path(), TWO_ENDPOINTS, TWO_KEYS);

    rename_endpoint(&config_dir, "local", "home").expect("test renames endpoint");

    let saved =
        std::fs::read_to_string(config_dir.join("snap.jsonc")).expect("test reads saved config");
    let value = snap_core::jsonc::parse_jsonc(&saved).expect("test parses saved");
    let endpoints = value["endpoints"].as_array().expect("test reads array");
    assert_eq!(endpoints[0]["name"], "home");
    assert_eq!(endpoints[1]["name"], "studio");

    let keys = read_credentials(&config_dir).expect("test reads saved keys");
    let home = find_api_key(&keys, "home").expect("test looks up renamed key");
    let studio = find_api_key(&keys, "studio").expect("test looks up kept key");
    assert_eq!(home.expose(), "local-value");
    assert_eq!(studio.expose(), "studio-value");
    assert!(find_api_key(&keys, "local").is_none());
}

#[test]
fn rename_without_credentials_key_still_renames_endpoint() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_config(base.path(), TWO_ENDPOINTS);

    rename_endpoint(&config_dir, "studio", "lab").expect("test renames endpoint without key");

    let saved =
        std::fs::read_to_string(config_dir.join("snap.jsonc")).expect("test reads saved config");
    let value = snap_core::jsonc::parse_jsonc(&saved).expect("test parses saved");
    let endpoints = value["endpoints"].as_array().expect("test reads array");
    assert_eq!(endpoints[1]["name"], "lab");
}

#[test]
fn remove_drops_endpoint_and_credentials_key() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_config_and_credentials(base.path(), TWO_ENDPOINTS, TWO_KEYS);

    remove_endpoint(&config_dir, "local").expect("test removes endpoint");

    let saved =
        std::fs::read_to_string(config_dir.join("snap.jsonc")).expect("test reads saved config");
    let value = snap_core::jsonc::parse_jsonc(&saved).expect("test parses saved");
    let endpoints = value["endpoints"].as_array().expect("test reads array");
    assert_eq!(endpoints.len(), 1);
    assert_eq!(endpoints[0]["name"], "studio");

    let keys = read_credentials(&config_dir).expect("test reads saved keys");
    assert!(find_api_key(&keys, "local").is_none());
    let studio = find_api_key(&keys, "studio").expect("test looks up kept key");
    assert_eq!(studio.expose(), "studio-value");
}

#[test]
fn remove_without_credentials_key_still_removes_endpoint() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_config(base.path(), TWO_ENDPOINTS);

    remove_endpoint(&config_dir, "studio").expect("test removes endpoint without key");

    let saved =
        std::fs::read_to_string(config_dir.join("snap.jsonc")).expect("test reads saved config");
    let value = snap_core::jsonc::parse_jsonc(&saved).expect("test parses saved");
    let endpoints = value["endpoints"].as_array().expect("test reads array");
    assert_eq!(endpoints.len(), 1);
    assert_eq!(endpoints[0]["name"], "local");
}
