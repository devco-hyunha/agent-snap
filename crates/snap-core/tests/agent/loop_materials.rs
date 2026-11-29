//! 03-2 루프 시험 재료 자리. 모의 서버 왕복 조립·가짜 도구 등록·스크립트 만들기 창구만 담음.

use std::path::Path;
use std::time::Duration;

use snap_core::agent::AgentLoop;
use snap_core::agent::LoopOutcome;
use snap_core::agent::LoopRequest;
use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::llm::EndpointKind;
use snap_core::llm::HttpTransport;
use snap_core::llm::TransportTimings;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;
use snap_core::tools::ToolRegistry;
use tokio_util::sync::CancellationToken;

use crate::materials::FakeTool;
use crate::materials::approver;
use crate::materials::test_dir;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::script::StreamStop;
use crate::server::MockServer;
use crate::stream_payload::data_line;
use crate::stream_payload::delta_payload;

/// 시험용 넉넉한 전송 시간 값.
pub(crate) const TEST_TIMINGS: TransportTimings = TransportTimings {
    connect: Duration::from_millis(500),
    header_wait: Duration::from_secs(5),
    stream_idle: Duration::from_secs(5),
};

/// 시험용 모델 식별 값.
pub(crate) const MODEL_ID: &str = "loop-model";

/// 시험용 과제 원문.
pub(crate) const TASK: &str = "과제 한 개";

/// 시험용 규범 본문.
pub(crate) const NORMS: &str = "규범 한 줄";

/// 시험용 도구 이름.
pub(crate) const TOOL_NAME: &str = "fake_tool";

/// 성공 결과 본문.
pub(crate) const TOOL_CONTENT: &str = "도구 결과 본문";

/// 최종 답 본문.
pub(crate) const FINAL_CONTENT: &str = "최종 답";

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만든다.
#[allow(clippy::expect_used)]
pub(crate) fn config() -> Config {
    config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 기본 루프 입력.
pub(crate) fn loop_request() -> LoopRequest {
    LoopRequest::new(MODEL_ID, TASK, NORMS, test_dir().as_path())
}

/// content 조각 원문.
pub(crate) fn content_chunk(text: &str) -> String {
    data_line(&delta_payload(serde_json::json!({ "content": text })))
}

/// 도구 호출 조각 원문. `id`·`function.name`·`function.arguments`를 함께 담음.
pub(crate) fn tool_call_chunk(id: &str, name: &str, arguments: &str) -> String {
    data_line(&delta_payload(serde_json::json!({
        "tool_calls": [{
            "index": 0,
            "id": id,
            "function": { "name": name, "arguments": arguments }
        }]
    })))
}

/// 성공 결과를 내는 가짜 도구 하나를 등록한 목록.
pub(crate) fn registry() -> ToolRegistry {
    registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    )
}

/// 등록 목록에 가짜 도구 하나를 등록함.
pub(crate) fn registry_with(writes: bool, outcome: ToolOutcome) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let tool = FakeTool::new(TOOL_NAME, writes, outcome);
    let Ok(()) = registry.register(Box::new(tool)) else {
        return registry;
    };
    registry
}

/// 모의 서버에 왕복 여러 번분의 응답 스크립트를 순서대로 넣고, 루프를 돌려 결과를 받음.
#[allow(clippy::expect_used)]
pub(crate) async fn run_with_rounds(
    server: &MockServer,
    registry: &ToolRegistry,
    config: &Config,
    request: &LoopRequest,
    rounds: Vec<Vec<String>>,
) -> LoopOutcome {
    let scripts: Vec<MockScript> = rounds
        .into_iter()
        .map(|chunks| MockScript::ok().with_body(body_steps(&chunks)))
        .collect();
    run_with_scripts(server, registry, config, request, &scripts).await
}

/// 모의 서버에 응답 스크립트를 순서대로 넣고 루프를 돌려 결과를 받음.
#[allow(clippy::expect_used)]
pub(crate) async fn run_with_scripts(
    server: &MockServer,
    registry: &ToolRegistry,
    config: &Config,
    request: &LoopRequest,
    scripts: &[MockScript],
) -> LoopOutcome {
    for script in scripts {
        server.enqueue(script.clone());
    }
    let transport = HttpTransport::with_timings(
        &format!("{}/v1", server.base_url()),
        EndpointKind::Openai,
        None,
        TEST_TIMINGS,
    );
    let working_dir = test_dir();
    let approver = approver();
    let context = ToolContext::new(working_dir.as_path(), config, &approver);
    let loop_ = AgentLoop::new(&transport, registry, context);
    loop_.run(request, CancellationToken::new()).await
}

/// 왕복 하나분의 응답 스크립트를 넣고 루프를 돌려 결과를 받음.
pub(crate) async fn run_with_chunks(
    server: &MockServer,
    registry: &ToolRegistry,
    config: &Config,
    request: &LoopRequest,
    chunks: Vec<String>,
) -> LoopOutcome {
    run_with_rounds(server, registry, config, request, vec![chunks]).await
}

/// 모의 서버 본문 규칙으로 조각을 옮김.
fn body_steps(chunks: &[String]) -> Vec<StreamStep> {
    let mut steps: Vec<StreamStep> = chunks
        .iter()
        .map(|chunk| StreamStep::chunk(chunk.clone()))
        .collect();
    steps.push(StreamStep::Stop(StreamStop::End));
    steps
}
