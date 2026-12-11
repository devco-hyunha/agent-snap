//! 단발 실행 주입 타입. 실행에 필요한 값만 담고 로직은 두지 않음.
//! 시험은 모의 클라이언트를 이 타입으로 주입함.

use crate::agent::LoopRequest;
use crate::llm::LlmClient;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;

/// 단발 실행 한 번에 넘기는 값 묶음.
pub struct RunInput<'a, C> {
    /// 루프 입력. 과제 원문과 상한이 이미 담김.
    pub request: &'a LoopRequest,

    /// 실행 창구. 제품 경로는 재시도 래퍼, 시험은 모의 클라이언트를 넣음.
    pub client: &'a C,

    /// 도구 실행에 주입할 등록 목록.
    pub registry: &'a ToolRegistry,

    /// 도구 실행 컨텍스트.
    pub context: ToolContext<'a>,
}

/// 주입 값으로 루프를 한 번 돌림.
pub async fn run_with_input<C: LlmClient>(input: RunInput<'_, C>) -> crate::agent::LoopOutcome {
    let cancel = crate::run::cancel::cancel_token();
    let agent = crate::agent::AgentLoop::new(input.client, input.registry, input.context);
    agent.run(input.request, cancel).await
}
