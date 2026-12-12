//! `/models` 목록 조립 시험. 설정 목록과 조회 목록이 나눠 담김 확인.

use std::path::Path;

use snap_core::agent::chat::config_entries;
use snap_core::agent::chat::listing_of;
use snap_core::config::config_from_str;

/// 모델 둘·엔드포인트 둘인 시험용 설정. 검증 규칙으로 거침.
#[allow(clippy::expect_used)]
fn config_two_endpoints() -> snap_core::config::Config {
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
    },
    {
      "name": "cloud",
      "base_url": "http://127.0.0.1:2/v1",
      "kind": "ollama",
      "models": [{ "name": "third-model", "id": "third-id" }]
    }
  ]
}"#;
    config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses")
}

#[test]
fn configured_list_carries_endpoint_and_model_names() {
    let entries = config_entries(&config_two_endpoints());

    assert_eq!(entries.len(), 3, "all configured models are listed");
    assert_eq!(entries[0].endpoint, "local");
    assert_eq!(entries[0].name, "first-model");
    assert_eq!(entries[2].endpoint, "cloud");
    assert_eq!(entries[2].name, "third-model");
}

#[test]
fn listing_keeps_configured_and_discovered_apart() {
    let listing = listing_of(
        &config_two_endpoints(),
        vec!["server-model-a".to_owned(), "server-model-b".to_owned()],
    );

    assert_eq!(
        listing.configured.len(),
        3,
        "configured list keeps setting models"
    );
    assert_eq!(
        listing.discovered.len(),
        2,
        "discovered list keeps endpoint models"
    );
    assert!(
        listing
            .configured
            .iter()
            .all(|entry| entry.endpoint == "local" || entry.endpoint == "cloud"),
        "configured entries only name endpoints and models"
    );
}

#[test]
fn empty_config_yields_empty_lists() {
    #[allow(clippy::expect_used)]
    let config = config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses");

    let listing = listing_of(&config, Vec::new());

    assert!(
        listing.configured.is_empty(),
        "no endpoints means no entries"
    );
    assert!(
        listing.discovered.is_empty(),
        "no discovery means no models"
    );
}
