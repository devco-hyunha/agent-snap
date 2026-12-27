//! 감시-교정 배선 감시체(`CorrectionWiring`) 시험. 설정(모드·상한)에서 온 값으로
//! 감지→교정→재요청 흐름, 상한 초과 중단, 모드별 분기를 모의 서버로 확인.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::llm::LlmClient;
use snap_core::llm::StreamReceiver;
use snap_core::locale::monitor::CORRECTION_LIMIT_EXCEEDED;
use snap_core::monitor::BreakFlag;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::CompositeMonitor;
use snap_core::monitor::CorrectionError;
use snap_core::monitor::CorrectionEvent;
use snap_core::monitor::CorrectionHandler;
use snap_core::monitor::CorrectionLoop;
use snap_core::monitor::CorrectionMode;
use snap_core::monitor::CorrectionWiring;
use snap_core::monitor::Detection;
use snap_core::monitor::LimitExceededFlag;
use snap_core::monitor::Monitor;
use tokio_util::sync::CancellationToken;

use crate::correct::materials::content_chunk;
use crate::correct::materials::transport;
use crate::materials::drift_hit;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;

/// 본문에 든 감지 표식. 언어 혼합 감시체가 이 표식을 보고 감지로 답함.
const OFFENDING_MARK: &str = "한자 漢字";

/// 배선이 남긴 단계 기록.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// 감지 받음.
    Detected,
    /// 전략 적용 재시도(회차).
    Retried(u32),
    /// 상한 초과로 중단.
    Stopped,
}

/// 감지 결과를 받아 기록에 남기고 성공 여부를 정하는 전략 콜백.
/// `succeed_at` 회차에 성공하고 그 전까지는 실패로 돌려 상한까지 돌게 만듦.
struct MarkHandler {
    /// 단계 기록.
    steps: Arc<Mutex<Vec<Step>>>,
    /// 성공할 회차. 0이면 끝내 실패(상한 초과 경로).
    succeed_at: u32,
}

impl MarkHandler {
    /// 기록과 성공 회차로 콜백 재료를 만듦.
    fn new(steps: Arc<Mutex<Vec<Step>>>, succeed_at: u32) -> Self {
        Self { steps, succeed_at }
    }

    /// 전략 콜백. 회차를 기록하고 성공 여부(회차 >= 성공 회차)를 돌려줌.
    /// 첫 시도(회차 1)는 감지 받음을 함께 기록함.
    fn apply(&self, event: &CorrectionEvent) -> bool {
        let mut steps = self.steps.lock().unwrap_or_else(|error| error.into_inner());
        if event.attempt == 1 {
            steps.push(Step::Detected);
        }
        steps.push(Step::Retried(event.attempt));
        self.succeed_at != 0 && event.attempt >= self.succeed_at
    }
}

/// 감지 표식이 있으면 감지 결과를 내는 청크 감시체를 조합에 넣고 배선 감시체를 만듦.
fn wiring(
    mode: CorrectionMode,
    max_attempts: u32,
    succeed_at: u32,
) -> (
    CorrectionWiring,
    Arc<Mutex<Vec<Step>>>,
    Arc<LimitExceededFlag>,
) {
    let steps: Arc<Mutex<Vec<Step>>> = Arc::new(Mutex::new(Vec::new()));
    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: BreakFlagHandle = Arc::new(BreakFlag::new());
    let mut composite = CompositeMonitor::new();
    composite.push(DetectMarkMonitor);
    let handler = {
        let handler = MarkHandler::new(Arc::clone(&steps), succeed_at);
        let handler: CorrectionHandler =
            Arc::new(move |event: &CorrectionEvent| handler.apply(event));
        handler
    };
    (
        CorrectionWiring::new(
            Box::new(composite),
            CorrectionLoop::with_limit(mode, max_attempts),
            handler,
            Arc::clone(&limit),
            break_flag,
            Arc::new(QuietSink) as Arc<dyn snap_core::monitor::MonitorEventSink>,
        ),
        steps,
        limit,
    )
}

/// 이벤트 없는 세션 로그 창구. 이 묶음은 교정 루프 단계만 보므로 이벤트를 남기지 않음.
struct QuietSink;

impl snap_core::monitor::MonitorEventSink for QuietSink {
    /// 이벤트를 받지 않음.
    fn record(
        &self,
        _event: snap_core::monitor::MonitorEvent<'_>,
    ) -> Result<(), snap_core::monitor::SessionLogError> {
        Ok(())
    }
}

/// 본문에 감지 표식이 있으면 언어 혼합 감지로 답하는 감시체.
struct DetectMarkMonitor;

impl Monitor for DetectMarkMonitor {
    /// 감지 표식이 있으면 감지 결과를 돌려줌.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        let FieldText::Text(text) = &chunk.content else {
            return Detection::None;
        };
        if text.contains(OFFENDING_MARK) {
            return Detection::Found(Box::new(drift_hit()));
        }
        Detection::None
    }

    /// 스텝 감시는 이 묶음에서 쓰지 않음.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}

/// 사용자 메시지 하나만 채운 요청.
fn request() -> ChatRequest {
    ChatRequest {
        model_id: "model-id".to_owned(),
        messages: vec![ChatMessage {
            role: "user".to_owned(),
            content: "hello".to_owned(),
            attachments: None,
        }],
        tools: Vec::new(),
        sampling: snap_core::config::Sampling {
            temperature: None,
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    }
}

/// 감지 표식이 든 스트림 스크립트.
fn offending_script() -> MockScript {
    MockScript::ok().with_body(vec![StreamStep::chunk(format!(
        "data: {{\"choices\":[{{\"delta\":{{\"content\":\"{OFFENDING_MARK}\"}}}}]}}\n\n"
    ))])
}

/// 자동 모드: 감지→교정→재요청. 상한 안에서 전략이 성공하면 재요청 후 멈춤.
#[tokio::test]
async fn auto_mode_detects_corrects_and_re_requests() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    // 첫 요청(감지 표식)과 재요청(깨끗한 본문) 스크립트를 순서대로 넣음.
    server.enqueue(offending_script());
    server.enqueue(MockScript::ok().with_body(vec![StreamStep::chunk(
        "data: {\"choices\":[{\"delta\":{\"content\":\"깨끗\"}}]}\n\n",
    )]));

    let (mut monitor, steps, _limit) = wiring(CorrectionMode::DetectAndCorrect, 3, 2);
    let client = transport(server.address());

    // 첫 요청: 서버가 흘린 델타를 감시체에 넘김 → 감지 → 재시도 1 실패 → 재시도 2 성공.
    let cancel = CancellationToken::new();
    let mut receiver = client
        .open(&request(), cancel)
        .await
        .expect("test opens first stream");
    let outcome = receiver.finish().expect("test finishes first stream");
    assert_eq!(
        outcome.delta.content, OFFENDING_MARK,
        "서버가 보낸 델타가 스트림을 타고 옴"
    );
    monitor.on_chunk(&content_chunk(OFFENDING_MARK));

    {
        let steps = steps.lock().unwrap_or_else(|error| error.into_inner());
        assert!(steps.contains(&Step::Detected), "감지 기록이 남음");
        let retried: Vec<u32> = steps
            .iter()
            .filter_map(|step| match step {
                Step::Retried(attempt) => Some(*attempt),
                _ => None,
            })
            .collect();
        assert_eq!(retried, vec![1, 2], "상한 안에서 성공할 때까지 재시도함");
        assert!(!steps.contains(&Step::Stopped), "성공하면 중단 기록이 없음");
        assert_eq!(
            server.requests().len(),
            1,
            "첫 요청만 서버가 받음(재요청 전)"
        );
    }

    // 재요청: 두 번째 스크립트(깨끗한 본문)를 열어 서버가 재요청을 받음을 확인.
    let mut receiver = client
        .open(&request(), CancellationToken::new())
        .await
        .expect("test opens retry stream");
    let retry = receiver.finish().expect("test finishes retry stream");
    assert_eq!(
        retry.delta.content, "깨끗",
        "재요청 응답이 스트림을 타고 옴"
    );
    assert_eq!(
        server.requests().len(),
        2,
        "서버는 첫 요청과 재요청을 모두 받음"
    );
    server.stop();
}

/// 자동 모드: 전략이 끝내 실패하면 상한 초과로 멈추고 중단 표시가 남음.
#[tokio::test]
async fn auto_mode_stops_when_limit_exceeded() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(offending_script());

    // 성공 회차 0 = 끝내 실패. 상한 2에서 멈춤.
    let (mut monitor, steps, limit) = wiring(CorrectionMode::DetectAndCorrect, 2, 0);
    monitor.on_chunk(&content_chunk(OFFENDING_MARK));

    let steps = steps.lock().unwrap_or_else(|error| error.into_inner());
    let retried: Vec<u32> = steps
        .iter()
        .filter_map(|step| match step {
            Step::Retried(attempt) => Some(*attempt),
            _ => None,
        })
        .collect();
    assert_eq!(retried, vec![1, 2], "상한만큼만 재시도함");
    assert!(
        limit.raised(),
        "상한 초과 표시가 남음(로케일 문구는 오류 타입이 정함)"
    );
    let error = CorrectionError::LimitExceeded;
    assert_eq!(
        error.to_string(),
        CORRECTION_LIMIT_EXCEEDED,
        "상한 초과 문구는 로케일 정본"
    );
    server.stop();
}

/// 감지만 모드: 전략을 적용하지 않고 감지만 남김.
#[tokio::test]
async fn detect_only_mode_does_not_retry() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(offending_script());

    let (mut monitor, steps, limit) = wiring(CorrectionMode::DetectOnly, 3, 0);
    monitor.on_chunk(&content_chunk(OFFENDING_MARK));

    let steps = steps.lock().unwrap_or_else(|error| error.into_inner());
    assert!(
        !steps.iter().any(|step| matches!(step, Step::Retried(_))),
        "감지만 모드는 전략을 적용하지 않음"
    );
    assert!(!limit.raised(), "감지만 모드는 상한 초과 표시가 없음");
    server.stop();
}

/// 완전 끄기 모드: 감시 자체가 돌지 않아 전략도 감지도 없음.
#[tokio::test]
async fn off_mode_does_not_run_correction() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(offending_script());

    let (mut monitor, steps, _limit) = wiring(CorrectionMode::Off, 3, 0);
    monitor.on_chunk(&content_chunk(OFFENDING_MARK));

    let steps = steps.lock().unwrap_or_else(|error| error.into_inner());
    assert!(steps.is_empty(), "완전 끄기 모드는 어떤 단계도 남기지 않음");
    server.stop();
}
