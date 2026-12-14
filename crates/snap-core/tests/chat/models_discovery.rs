//! `/models` 엔드포인트 조회 목록 확인(모의 서버). 설정 목록과 조회 목록이 나눠지고,
//! 조회 실패 엔드포인트는 빈 목록으로 넘는 확인.

use std::path::Path;

use snap_core::agent::chat::discover_all;
use snap_core::config::config_from_str;
use tokio_util::sync::CancellationToken;

use crate::script::MockScript;
use crate::script::StreamStep;
use crate::script::StreamStop;
use crate::server::MockServer;

/// 모델 없는 빈 엔드포인트 설정 두 개. 검증 규칙으로 거침.
#[allow(clippy::expect_used)]
fn config_two() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "local",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai"
    },
    {
      "name": "cloud",
      "base_url": "http://127.0.0.1:2/v1",
      "kind": "ollama"
    }
  ]
}"#;
    config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 모델 목록 `data` 응답 스크립트. 목록 조회는 `data:` 줄이 아닌 JSON 본문만 읽음.
fn models_script(ids: &[&str]) -> MockScript {
    let data: Vec<serde_json::Value> = ids
        .iter()
        .map(|id| serde_json::json!({ "id": id }))
        .collect();
    let payload = serde_json::json!({ "data": data }).to_string();
    MockScript::ok().with_body(vec![
        StreamStep::chunk(payload),
        StreamStep::Stop(StreamStop::End),
    ])
}

/// 실패 응답 스크립트. 조회 실패 엔드포인트 재료.
fn failure_script() -> MockScript {
    MockScript::with_status(500)
}

#[tokio::test]
#[allow(clippy::expect_used)]
async fn endpoint_models_are_listed_per_endpoint() {
    let server = MockServer::start().await.expect("server starts");
    server.enqueue(models_script(&["model-a", "model-b"]));

    let config = config_with_endpoint(&format!("{}/v1", server.base_url()), "openai");
    let found = discover_all(
        &config,
        &snap_core::config::HttpSettings::default(),
        None,
        &CancellationToken::new(),
    )
    .await;

    assert_eq!(found.len(), 1, "one endpoint is listed");
    assert_eq!(found[0].endpoint, "local");
    assert_eq!(
        found[0].models,
        vec!["model-a", "model-b"],
        "ids come back in order"
    );

    server.stop();
}

#[tokio::test]
#[allow(clippy::expect_used)]
async fn failed_endpoint_yields_empty_models() {
    let server = MockServer::start().await.expect("server starts");
    server.enqueue(failure_script());

    let config = config_with_endpoint(&format!("{}/v1", server.base_url()), "openai");
    let found = discover_all(
        &config,
        &snap_core::config::HttpSettings::default(),
        None,
        &CancellationToken::new(),
    )
    .await;

    assert_eq!(found.len(), 1, "endpoint is still listed");
    assert!(found[0].models.is_empty(), "failed lookup yields no models");

    server.stop();
}

/// 주소 하나만 들어간 엔드포인트 설정.
#[allow(clippy::expect_used)]
fn config_with_endpoint(base_url: &str, kind: &str) -> snap_core::config::Config {
    let text = format!(
        r#"{{
  "endpoints": [
    {{ "name": "local", "base_url": "{base_url}", "kind": "{kind}" }}
  ]
}}"#
    );
    config_from_str(&text, Path::new("test-snap.jsonc")).expect("test config parses")
}
