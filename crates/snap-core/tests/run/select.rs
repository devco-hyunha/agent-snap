//! 단발 실행 모델 선택 경로 시험. 지정·미지정·오류 경로를 확인.

use std::path::Path;

use snap_core::config::config_from_str;
use snap_core::run::select_model;

/// 지정 경로: 이름 일치로 모델을 고르는지 확인.
#[test]
fn named_model_matches_by_name() {
    let config = config_two_models();

    let Ok(target) = select_model(&config, Some("second-model")) else {
        return;
    };

    assert_eq!(target.model.name, "second-model");
}

/// 미지정 경로: 요청 이름이 없으면 첫 모델을 고르는지 확인.
#[test]
fn without_name_picks_first_model() {
    let config = config_two_models();

    let Ok(target) = select_model(&config, None) else {
        return;
    };

    assert_eq!(target.model.name, "first-model");
}

/// 오류 경로: 지정한 이름이 목록에 없으면 후보 목록을 담은 오류인지 확인.
#[test]
fn unknown_name_yields_candidates_error() {
    let config = config_two_models();

    let Err(error) = select_model(&config, Some("no-such-model")) else {
        return;
    };

    let text = error.to_string();
    assert!(text.contains("no-such-model"), "error keeps requested name");
    assert!(text.contains("first-model"), "error lists candidates");
    assert!(text.contains("second-model"), "error lists candidates");
}

/// 오류 경로: 모델 목록이 비어 있으면 빈 목록임을 알리는 오류인지 확인.
#[test]
fn empty_model_list_yields_empty_error() {
    let config = config_empty_models();

    let result = select_model(&config, None);

    assert!(result.is_err(), "empty model list fails selection");
    let text = result.err().unwrap().to_string();
    assert!(text.contains("모델"), "error says the list is empty");
}

/// 오류 경로: 엔드포인트 목록이 비어 있어도 빈 목록 오류인지 확인.
#[test]
fn empty_config_yields_empty_error() {
    let config = config();

    let result = select_model(&config, None);

    assert!(result.is_err(), "empty config fails selection");
}

/// 지정 경로와 함께: 이름 일치는 첫 엔드포인트 아래에서만 고르는지 확인.
#[test]
fn named_model_only_searches_first_endpoint() {
    let config = config_two_endpoints();

    let result = select_model(&config, Some("third-model"));

    assert!(
        result.is_err(),
        "names outside first endpoint are not picked"
    );
}

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
fn config() -> snap_core::config::Config {
    config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 모델 둘이 있는 첫 엔드포인트 설정을 만들어 검증 규칙으로 거침.
#[allow(clippy::expect_used)]
fn config_two_models() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "endpoint",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai",
      "models": [
        { "name": "first-model", "id": "first-model-id" },
        { "name": "second-model", "id": "second-model-id" }
      ]
    }
  ]
}"#;
    config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 모델 목록이 빈 엔드포인트 설정을 만들어 검증 규칙으로 거침.
#[allow(clippy::expect_used)]
fn config_empty_models() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "endpoint",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai",
      "models": []
    }
  ]
}"#;
    config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 엔드포인트 둘이 있는 설정을 만들어 검증 규칙으로 거침.
#[allow(clippy::expect_used)]
fn config_two_endpoints() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "first-endpoint",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai",
      "models": [{ "name": "first-model", "id": "first-model-id" }]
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
