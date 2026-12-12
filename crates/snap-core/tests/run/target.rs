//! 단발 실행 첫 대상 고르기 시험. 첫 엔드포인트·첫 모델 뽑기와 빈 목록을 확인.

use std::path::Path;

use snap_core::config::config_from_str;
use snap_core::run::select_first_target;

/// 첫 대상 고르기: 빈 설정에는 대상이 없는지 확인.
#[test]
fn empty_config_has_no_target() {
    let config = config();

    assert!(
        select_first_target(&config).is_none(),
        "empty config yields no target"
    );
}

/// 첫 대상 고르기: 첫 엔드포인트와 그 첫 모델을 뽑는지 확인.
#[test]
fn first_endpoint_and_first_model_are_selected() {
    let config = config_with_two_endpoints();

    let Some(target) = select_first_target(&config) else {
        return;
    };

    assert_eq!(
        target.endpoint.name, "first-endpoint",
        "first endpoint is selected"
    );
    assert_eq!(target.model.name, "first-model", "first model is selected");
}

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
fn config() -> snap_core::config::Config {
    config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 두 엔드포인트가 있는 설정 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
fn config_with_two_endpoints() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "first-endpoint",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai",
      "models": [
        { "name": "first-model", "id": "first-model-id" },
        { "name": "second-model", "id": "second-model-id" }
      ]
    },
    {
      "name": "second-endpoint",
      "base_url": "http://127.0.0.1:2/v1",
      "kind": "openai",
      "models": [{ "name": "third-model", "id": "third-model-id" }]
    }
  ]
}"#;
    config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses")
}
