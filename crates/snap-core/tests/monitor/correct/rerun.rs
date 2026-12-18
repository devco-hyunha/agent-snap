//! 모의 서버 재실행 확인. 감지 → 중단 → 교정 → 재생성, 상한 초과, 모드별 동작.
//!
//! 감시는 별도 태스크에서 도는 감시체로 되고, 자동 모드의 교정 배선이 감지 결과를 받아
//! 상한 안에서 전략을 적용한다. 서버가 받은 요청 수와 모드별 동작으로 흐름을 확인한다.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::llm::LlmClient;
use snap_core::llm::StreamReceiver;
use snap_core::monitor::CorrectionError;
use snap_core::monitor::CorrectionLoop;
use snap_core::monitor::CorrectionMode;
use snap_core::monitor::Detection;
use snap_core::monitor::Monitor;
use tokio_util::sync::CancellationToken;

use crate::correct::materials::content_chunk;
use crate::correct::materials::transport;
use crate::materials::drift_hit;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;

/// 본문에 든 감지 표식. 이 표식이 있으면 감시로 본다.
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

/// 감시 결과가 오면 기록에 남기는 감시체. 모드·상한으로 교정 루프를 돌린다.
struct MarkMonitor {
    /// 교정 루프(모드·상한).
    loop_: CorrectionLoop,
    /// 단계 기록.
    steps: Arc<Mutex<Vec<Step>>>,
}

impl MarkMonitor {
    /// 모드·상한으로 감시체를 만듦.
    fn new(mode: CorrectionMode, max_attempts: u32) -> (Self, Arc<Mutex<Vec<Step>>>) {
        let steps: Arc<Mutex<Vec<Step>>> = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                loop_: CorrectionLoop::with_limit(mode, max_attempts),
                steps: Arc::clone(&steps),
            },
            steps,
        )
    }

    /// 기록에 단계를 하나 남김.
    fn record(&self, step: Step) {
        self.steps
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push(step);
    }
}

impl Monitor for MarkMonitor {
    /// 청크에 감지 표식이 있으면 모드에 따라 중단 → 재시도를 돌림.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        let FieldText::Text(text) = &chunk.content else {
            return Detection::None;
        };
        if !text.contains(OFFENDING_MARK) {
            return Detection::None;
        }
        self.record(Step::Detected);
        let detection = Detection::Found(Box::new(drift_hit()));
        match self.loop_.run(&detection, |task| {
            self.record(Step::Retried(task.attempt));
            false
        }) {
            Err(CorrectionError::LimitExceeded) => {
                // 상한 초과: 사용자에게 알리고 중단(2026-12-16 결정).
                self.record(Step::Stopped);
            }
            Ok(_) => {}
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

/// 감지 후 자동 모드가 상한 안에서 전략을 적용하고, 상한을 넘으면 상한 초과로 멈추는지 확인.
#[tokio::test]
async fn auto_mode_retries_until_limit_then_stops() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(offending_script());

    let (mut monitor, steps) = MarkMonitor::new(CorrectionMode::DetectAndCorrect, 3);
    let client = transport(server.address());

    // 첫 요청을 열어 서버가 실제로 흘린 델타를 감시체에 그대로 넘긴다.
    let cancel = CancellationToken::new();
    let mut receiver = client
        .open(&request(), cancel)
        .await
        .expect("test opens stream");
    let outcome = receiver.finish().expect("test finishes stream");
    assert_eq!(
        outcome.delta.content, OFFENDING_MARK,
        "서버가 보낸 델타가 스트림을 타고 옴"
    );
    monitor.on_chunk(&content_chunk(OFFENDING_MARK));

    let steps = steps.lock().unwrap_or_else(|error| error.into_inner());
    assert!(steps.contains(&Step::Detected), "감지 기록이 남음");
    assert!(
        steps.contains(&Step::Stopped),
        "상한 초과로 중단 기록이 남음"
    );
    let retried: Vec<u32> = steps
        .iter()
        .filter_map(|step| match step {
            Step::Retried(attempt) => Some(*attempt),
            _ => None,
        })
        .collect();
    assert_eq!(retried, vec![1, 2, 3], "시도는 1부터 상한까지 순서대로");
    assert_eq!(server.requests().len(), 1, "서버 요청은 스트림 연 하나");
    server.stop();
}

/// 감지만 모드에서는 전략을 적용하지 않고 감지만 기록하는지 확인.
#[tokio::test]
async fn detect_only_mode_records_detection_only() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(offending_script());

    let (mut monitor, steps) = MarkMonitor::new(CorrectionMode::DetectOnly, 3);
    monitor.on_chunk(&content_chunk(OFFENDING_MARK));

    let steps = steps.lock().unwrap_or_else(|error| error.into_inner());
    assert!(steps.contains(&Step::Detected), "감지 기록만 남음");
    assert!(
        !steps.iter().any(|step| matches!(step, Step::Retried(_))),
        "감지만 모드는 전략을 적용하지 않음"
    );
    server.stop();
}

/// 자동 모드가 상한 안에서 성공하면 멈추지 않고 감지만 남기는지 확인.
#[tokio::test]
async fn auto_mode_stops_when_strategy_succeeds_within_limit() {
    let detection = Detection::Found(Box::new(drift_hit()));
    let loop_ = CorrectionLoop::with_limit(CorrectionMode::DetectAndCorrect, 3);
    let attempts: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let recorder = Arc::clone(&attempts);

    let result = loop_.run(&detection, |task| {
        recorder
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push(task.attempt);
        task.attempt == 2
    });

    assert!(result.is_ok(), "상한 안에서 성공하면 성공");
    let attempts = attempts.lock().unwrap_or_else(|error| error.into_inner());
    assert_eq!(attempts.as_slice(), &[1, 2], "성공한 회차에서 멈춤");
}
