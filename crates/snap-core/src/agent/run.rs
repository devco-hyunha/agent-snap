//! 스트림 수신과 라운드 기록으로 루프를 돌림.
//! 요청 본문 조립은 `chat_request`. 같은 요청 재시도는 두지 않음.

use tokio_util::sync::CancellationToken;

use crate::agent::chat_request::chat_request;
use crate::agent::detect::tool_unsupported_of;
use crate::agent::fallback::FallbackPoint;
use crate::agent::loop_record::at_round_limit;
use crate::agent::loop_record::record_assistant;
use crate::agent::loop_record::record_tool_results;
use crate::agent::loop_record::start_record;
use crate::agent::outcome::LoopAnswer;
use crate::agent::outcome::LoopOutcome;
use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::llm::LlmClient;
use crate::llm::StreamOutcome;
use crate::llm::StreamReceiver;
use crate::llm::TransportError;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;

/// 루프 왕복 창구.
pub struct AgentLoop<'a, C> {
    /// 클라이언트 트레이트. 재시도 래퍼도 같은 트레이트로 받음.
    client: &'a C,

    /// 등록 목록. 이름 조회와 `tools` 조립의 한곳 정본.
    registry: &'a ToolRegistry,

    /// 도구 실행에 주입하는 작업 폴더·설정·승인자.
    context: ToolContext<'a>,
}

impl<'a, C: LlmClient> AgentLoop<'a, C> {
    /// 루프 창구 만들기.
    pub const fn new(client: &'a C, registry: &'a ToolRegistry, context: ToolContext<'a>) -> Self {
        Self {
            client,
            registry,
            context,
        }
    }

    /// 루프를 끝까지 돌림.
    /// 도구 라운드 카운터는 시작 때 0으로 리셋.
    pub async fn run(&self, request: &LoopRequest, cancel: CancellationToken) -> LoopOutcome {
        let mut record = start_record(request);
        let mut rounds: u32 = 0;
        loop {
            if at_round_limit(request, rounds) {
                return LoopOutcome::TurnLimit { record };
            }
            let outcome = match self.send(request, &record, &cancel).await {
                Ok(outcome) => outcome,
                Err(error) => {
                    let Some(unsupported) = tool_unsupported_of(&error) else {
                        return LoopOutcome::Failed { error, record };
                    };
                    return LoopOutcome::Unsupported {
                        error: unsupported,
                        record,
                    };
                }
            };
            let delta = outcome.delta;
            let calls = record_assistant(&mut record, &delta);
            if calls.is_empty() {
                return LoopOutcome::Answered(LoopAnswer {
                    content: delta.content,
                    fallback: Some(FallbackPoint::NoToolCallText),
                    record,
                });
            }
            rounds = rounds.saturating_add(1);
            record_tool_results(&mut record, &calls, self.registry, &self.context);
        }
    }

    /// 기록을 요청 본문으로 보내 합친 응답을 받음.
    async fn send(
        &self,
        request: &LoopRequest,
        record: &MessageRecord,
        cancel: &CancellationToken,
    ) -> Result<StreamOutcome, TransportError> {
        let chat = chat_request(request, record, self.registry);
        let mut receiver = self.client.open(&chat, cancel.clone()).await?;
        receiver.finish()
    }
}
