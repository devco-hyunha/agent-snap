//! 루프 왕복 창구. 스트림 수신과 왕복 호출로 흐름을 돌림.
//! 요청 본문 조립은 `chat_request`, 종료 결과 조립은 `exit`, 왕복 하나분은 `round`가 맡음.

use tokio_util::sync::CancellationToken;

use crate::agent::chat_request::chat_request;
use crate::agent::exit::send_failure;
use crate::agent::exit::turn_limit;
use crate::agent::fallback::FallbackPoint;
use crate::agent::format::FormatState;
use crate::agent::format::ToolCallFormat;
use crate::agent::loop_record::at_round_limit;
use crate::agent::loop_record::start_record;
use crate::agent::outcome::LoopOutcome;
use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::agent::round::openai_round;
use crate::agent::round::text_round;
use crate::agent::wake::tick;
use crate::llm::LlmClient;
use crate::llm::StreamOutcome;
use crate::llm::StreamReceiver;
use crate::llm::TransportError;
use crate::monitor::StepMonitorContext;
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

    /// 턴용 감시-교정 상태를 컨텍스트에 심음. 감시가 도는 모드에서만 부름.
    /// 도구 왕복이 같은 손을 읽어 감지 결과를 재요청·이벤트·상한과 이어 붙임.
    pub fn arm_monitor(&self, state: StepMonitorContext) {
        self.context.set_monitor_state(state);
    }

    /// 도구 실행 컨텍스트를 읽음. 감시 상태 확인창과 같은 취지(실행 동작은 바꾸지 않음).
    #[must_use]
    pub const fn context(&self) -> &ToolContext<'a> {
        &self.context
    }

    /// 루프를 끝까지 돌림.
    /// 도구 라운드 카운터는 시작 때 0으로 리셋.
    pub async fn run(&self, request: &LoopRequest, cancel: CancellationToken) -> LoopOutcome {
        self.run_with_candidate(request, None, cancel).await
    }

    /// 직전 전환 후보와 함께 루프를 돌림.
    /// `auto` 선언에서 텍스트 후보가 이어지면 2회 연속으로 보고 글자 형식으로 시작함.
    pub async fn run_with_candidate(
        &self,
        request: &LoopRequest,
        candidate: Option<FallbackPoint>,
        cancel: CancellationToken,
    ) -> LoopOutcome {
        let mut record = start_record(request);
        let prior_text = matches!(candidate, Some(FallbackPoint::NoToolCallText));
        let mut state = FormatState::new(request.tool_call_format, prior_text);
        let mut rounds: u32 = 0;
        loop {
            if at_round_limit(request, rounds) {
                return turn_limit(record, &state);
            }
            let format = state.format();
            let delta = match self.send(request, &record, &cancel, format).await {
                Ok(outcome) => outcome.delta,
                Err(error) => {
                    return send_failure(error, record, &mut state, rounds);
                }
            };
            let answer = match format {
                ToolCallFormat::Text => {
                    text_round(
                        &mut record,
                        &delta,
                        &mut state,
                        self.registry,
                        &self.context,
                    )
                    .await
                }
                ToolCallFormat::Openai | ToolCallFormat::Auto => {
                    openai_round(
                        &mut record,
                        &delta,
                        &mut state,
                        rounds,
                        self.registry,
                        &self.context,
                    )
                    .await
                }
            };
            if let Some(answer) = answer {
                return answer;
            }
            // 왕복 사이 점검: 종료 확인이 있으면 기록에 쌓고 다음 왕복으로 넘어감(순수 폴링 금지).
            tick(&mut record, &self.context);
            rounds = rounds.saturating_add(1);
        }
    }

    /// 기록을 요청 본문으로 보내 합친 응답을 받음.
    async fn send(
        &self,
        request: &LoopRequest,
        record: &MessageRecord,
        cancel: &CancellationToken,
        format: ToolCallFormat,
    ) -> Result<StreamOutcome, TransportError> {
        let chat = chat_request(request, record, self.registry, format);
        let mut receiver = self.client.open(&chat, cancel.clone()).await?;
        receiver.finish()
    }
}
