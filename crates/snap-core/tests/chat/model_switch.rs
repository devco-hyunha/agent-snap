//! 모델 교체 상태 시험. 교체 뒤 모델 식별 값이 바뀌고 후보 목록이 나오는 확인.

use std::path::Path;

use snap_core::agent::chat::ModelSwitch;
use snap_core::agent::chat::selection_keys;
use snap_core::agent::chat::switch_failed_text;
use snap_core::config::config_from_str;

/// 모델 둘인 시험용 설정. 검증 규칙으로 거침.
#[allow(clippy::expect_used)]
fn config() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "local",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai",
      "models": [
        { "name": "first-model", "id": "first-id" },
        { "name": "second-model", "id": "second-id" }
      ]
    }
  ]
}"#;
    config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses")
}

#[test]
fn switch_changes_model_id_for_the_next_request() {
    let mut current = ModelSwitch::new("first-id", "first-model");
    current
        .switch_to(&config(), "local/second-model")
        .expect("switch works");

    assert_eq!(
        current.model_id(),
        "second-id",
        "next request uses new model id"
    );
    assert_eq!(current.model_name(), "second-model", "display name follows");
}

#[test]
fn switch_rejects_unknown_model_and_keeps_current() {
    let mut current = ModelSwitch::new("first-id", "first-model");

    let result = current.switch_to(&config(), "local/no-such-model");

    assert!(result.is_err(), "unknown model fails the switch");
    assert_eq!(current.model_id(), "first-id", "current model stays");
}

#[test]
fn switch_rejects_key_without_separator() {
    let mut current = ModelSwitch::new("first-id", "first-model");

    let result = current.switch_to(&config(), "first-model");

    assert!(result.is_err(), "key without separator fails");
}

#[test]
fn selection_keys_use_endpoint_and_model_names() {
    let keys = selection_keys(&config());

    assert_eq!(keys, vec!["local/first-model", "local/second-model"]);
}

#[test]
fn switch_failed_text_lists_candidates() {
    let text = switch_failed_text(&["local/first-model".to_owned()]);

    assert!(
        text.contains("local/first-model"),
        "failure text lists the candidates"
    );
}
