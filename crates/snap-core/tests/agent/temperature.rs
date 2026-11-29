//! 기본 온도 책임 시험: 요청 본문 온도가 0인지와 기본 상한 값만 봄.

use snap_core::agent::LoopLimits;
use snap_core::consts::agent::DEFAULT_AGENT_TEMPERATURE;
use snap_core::consts::agent::DEFAULT_MAX_TOOL_ROUNDS;
use snap_core::tools::ToolOutcome;

use crate::loop_materials::FINAL_CONTENT;
use crate::loop_materials::config;
use crate::loop_materials::content_chunk;
use crate::loop_materials::loop_request;
use crate::loop_materials::registry_with;
use crate::loop_materials::run_with_chunks;
use crate::server::MockServer;

#[tokio::test]
async fn request_body_carries_zero_temperature() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry_with(
        false,
        ToolOutcome::Success {
            content: "결과".to_owned(),
        },
    );
    let config = config();
    let chunks = vec![content_chunk(FINAL_CONTENT)];

    let _ = run_with_chunks(&server, &registry, &config, &loop_request(), chunks).await;

    let requests = server.requests().snapshot();
    assert!(!requests.is_empty(), "loop sends one request");
    let Some(first) = requests.first() else {
        return;
    };
    let body: serde_json::Value =
        serde_json::from_str(&first.body_text()).expect("recorded body is json");
    assert_eq!(
        body.get("temperature"),
        Some(&serde_json::json!(DEFAULT_AGENT_TEMPERATURE)),
        "loop sends temperature 0 by default"
    );

    server.stop();
}

#[test]
fn default_limits_carry_consts_values() {
    let limits = LoopLimits::default();
    assert_eq!(
        limits.max_tool_rounds, DEFAULT_MAX_TOOL_ROUNDS,
        "default upper bound comes from consts"
    );
    assert_eq!(
        limits.sampling.temperature,
        Some(DEFAULT_AGENT_TEMPERATURE),
        "default sampling temperature is 0"
    );
}
