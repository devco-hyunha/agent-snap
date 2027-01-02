//! 루프 출력 확인용 모의 클라이언트. 답·연결 실패·미지원 3종과 수신자를 제공.

use std::future::Ready;
use std::time::Instant;

use snap_core::llm::ChatRequest;
use snap_core::llm::Delta;
use snap_core::llm::LlmClient;
use snap_core::llm::StreamOutcome;
use snap_core::llm::StreamReceiver;
use snap_core::llm::StreamTimings;
use snap_core::llm::TransportError;
use snap_core::llm::Usage;
use tokio_util::sync::CancellationToken;

/// 답을 정해 둔 모의 클라이언트.
pub struct MockClient {
    /// 스트림 끝에 실을 답 본문.
    pub content: String,

    /// 마지막 청크의 종료 이유. 없으면 없음.
    pub finish_reason: Option<String>,

    /// 마지막 청크의 생성 토큰 수. 없으면 없음.
    pub completion_tokens: Option<u64>,
}

impl LlmClient for MockClient {
    type Open<'a> = Ready<Result<MockReceiver, TransportError>>;
    type Receiver = MockReceiver;

    fn open(&self, _request: &ChatRequest, _cancel: CancellationToken) -> Self::Open<'_> {
        std::future::ready(Ok(MockReceiver {
            content: self.content.clone(),
            finish_reason: self.finish_reason.clone(),
            completion_tokens: self.completion_tokens,
        }))
    }
}

/// 답만 담는 모의 수신자.
pub struct MockReceiver {
    /// 끝낼 때 돌려줄 답 본문.
    content: String,

    /// 끝낼 때 돌려줄 종료 이유.
    finish_reason: Option<String>,

    /// 끝낼 때 돌려줄 생성 토큰 수.
    completion_tokens: Option<u64>,
}

impl StreamReceiver for MockReceiver {
    fn push(&mut self, _bytes: &[u8]) -> Result<(), TransportError> {
        Ok(())
    }

    fn finish(&mut self) -> Result<StreamOutcome, TransportError> {
        let now = Instant::now();
        Ok(StreamOutcome {
            delta: Delta {
                content: std::mem::take(&mut self.content),
                finish_reason: self.finish_reason.take(),
                usage: self.completion_tokens.map(|completion_tokens| Usage {
                    prompt_tokens: None,
                    completion_tokens: Some(completion_tokens),
                    total_tokens: None,
                    cached_tokens: None,
                }),
                ..Delta::default()
            },
            timings: StreamTimings {
                request_start: now,
                first_token: Some(now),
                last_token: Some(now),
            },
        })
    }
}

/// 연결 실패를 내는 모의 클라이언트.
pub struct FailingClient;

impl LlmClient for FailingClient {
    type Open<'a> = Ready<Result<MockReceiver, TransportError>>;
    type Receiver = MockReceiver;

    fn open(&self, _request: &ChatRequest, _cancel: CancellationToken) -> Self::Open<'_> {
        std::future::ready(Err(TransportError::Cancelled))
    }
}

/// 미지원 상태 코드를 내는 모의 클라이언트.
pub struct UnsupportedClient;

impl LlmClient for UnsupportedClient {
    type Open<'a> = Ready<Result<MockReceiver, TransportError>>;
    type Receiver = MockReceiver;

    fn open(&self, _request: &ChatRequest, _cancel: CancellationToken) -> Self::Open<'_> {
        std::future::ready(Err(unsupported_status_error()))
    }
}

/// 미지원 표 코드로 상태 오류를 만듦.
fn unsupported_status_error() -> TransportError {
    TransportError::status(
        snap_core::consts::agent::TOOL_UNSUPPORTED_STATUS_CODES[0],
        snap_core::llm::RedactedSummary::new(String::new()),
        None,
    )
}
