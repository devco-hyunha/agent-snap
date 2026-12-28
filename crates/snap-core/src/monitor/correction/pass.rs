//! 재요청 감싼기 선택 정본.
//! 모드에 따라 재시도 래퍼에 넣을 감싼기를 자동 교정 감싼기 또는 전송 그대로로 고름.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use crate::config::MonitorStrategySettings;
use crate::llm::ChatRequest;
use crate::llm::HttpTransport;
use crate::llm::LlmClient;
use crate::llm::RestoreReceiver;
use crate::llm::TransportError;
use crate::monitor::correction::events::BreakFlagHandle;
use crate::monitor::correction::events::CorrectionEvent;
use crate::monitor::correction::events::CorrectionHandler;
use crate::monitor::correction::limit::LimitExceededFlag;
use crate::monitor::correction::retry::CorrectionRetryClient;

/// 모드에 따라 재시도 래퍼에 넣을 감싼기. 자동 모드는 재요청 감싼기, 그 밖은 전송 그대로.
pub enum CorrectionPass {
    /// 자동 모드: 재요청 감싼기.
    Wrapped(CorrectionRetryClient<HttpTransport>),
    /// 그 밖 모드: 감싼기 없음(전송 그대로).
    Plain(HttpTransport),
}

impl Clone for CorrectionPass {
    /// 안쪽 전송·감싼기를 그대로 복사함. 공유 손은 참조 수만 늘림.
    fn clone(&self) -> Self {
        match self {
            Self::Wrapped(client) => Self::Wrapped(client.clone()),
            Self::Plain(client) => Self::Plain(client.clone()),
        }
    }
}

impl LlmClient for CorrectionPass {
    type Open<'a> =
        Pin<Box<dyn Future<Output = Result<RestoreReceiver, TransportError>> + Send + 'a>>;

    type Receiver = RestoreReceiver;

    /// 요청을 보내 스트림 수신자를 받음. 고른 감싼기에 그대로 넘김.
    fn open(&self, request: &ChatRequest, cancel: CancellationToken) -> Self::Open<'_> {
        match self {
            Self::Wrapped(client) => client.open(request, cancel),
            Self::Plain(client) => client.open(request, cancel),
        }
    }
}

/// 자동 모드 클라이언트를 재요청 감싼기로 감쌈.
#[must_use]
pub fn correction_client(
    client: HttpTransport,
    break_flag: BreakFlagHandle,
    limit: Arc<LimitExceededFlag>,
    strategy: MonitorStrategySettings,
) -> CorrectionRetryClient<HttpTransport> {
    CorrectionRetryClient::new(client, break_flag, limit, strategy)
}

/// 모드에 맞춰 재시도 래퍼에 넣을 감싼기를 고쳐 만듦.
#[must_use]
pub fn correction_pass(
    correcting: bool,
    transport: HttpTransport,
    break_flag: BreakFlagHandle,
    limit: Arc<LimitExceededFlag>,
    strategy: MonitorStrategySettings,
) -> CorrectionPass {
    if correcting {
        CorrectionPass::Wrapped(correction_client(transport, break_flag, limit, strategy))
    } else {
        CorrectionPass::Plain(transport)
    }
}

/// 전략 적용 콜백. 상한 초과 표시가 서 있으면 거짓을 돌려 배선을 멈춤.
#[must_use]
pub fn correction_handler(limit: Arc<LimitExceededFlag>) -> CorrectionHandler {
    Arc::new(move |_event: &CorrectionEvent| !limit.raised())
}
