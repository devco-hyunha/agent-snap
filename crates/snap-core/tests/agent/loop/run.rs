//! 루프 실행 재료. 모의 서버에 응답 스크립트를 넣고 루프를 돌려 결과를 받음.
//! 응답 조각 재료(`response_chunks`)·도구 등록 재료(`registry`)·루프 입력 재료(`materials`)와 함께 씀.

use snap_core::agent::AgentLoop;
use snap_core::agent::FallbackPoint;
use snap_core::agent::LoopOutcome;
use snap_core::agent::LoopRequest;
use snap_core::config::Config;
use snap_core::llm::EndpointKind;
use snap_core::llm::HttpTransport;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolRegistry;
use snap_core::tools::background::BackgroundList;
use tokio_util::sync::CancellationToken;

use crate::r#loop::materials::TEST_TIMINGS;
use crate::materials::test_config_dir;
use crate::materials::test_dir;
use crate::response_chunks::body_steps;
use crate::script::MockScript;
use crate::server::MockServer;
use crate::static_approver::approver;

/// 모의 서버 응답 스크립트로 루프를 돌려 결과를 받음.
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
    run_with_candidate(server, registry, config, request, None, scripts).await
}

/// 직전 전환 후보와 함께 루프를 돌려 결과를 받음. `auto` 선언의 2회 연속 확정을 볼 때 씀.
#[allow(clippy::expect_used)]
pub(crate) async fn run_with_candidate(
    server: &MockServer,
    registry: &ToolRegistry,
    config: &Config,
    request: &LoopRequest,
    candidate: Option<FallbackPoint>,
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
    let config_dir = test_config_dir();
    let approver = approver();
    let background = BackgroundList::new();
    let context = ToolContext::new(
        working_dir.as_path(),
        config_dir.as_path(),
        config,
        &approver,
        CancellationToken::new(),
        &background,
    );
    let loop_ = AgentLoop::new(&transport, registry, context);
    loop_
        .run_with_candidate(request, candidate, CancellationToken::new())
        .await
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
