//! 재요청 감싼기 선택. 모드별로 재시도 래퍼에 넣을 감싼기를 고름.
//! 자동 모드는 재요청 감싼기로, 그 밖 모드는 전송 그대로 씀.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use snap_core::config::MonitorStrategySettings;
use snap_core::llm::ChatRequest;
use snap_core::llm::HttpTransport;
use snap_core::llm::LlmClient;
use snap_core::llm::RestoreReceiver;
use snap_core::llm::TransportError;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::CorrectionEvent;
use snap_core::monitor::CorrectionHandler;
use snap_core::monitor::CorrectionRetryClient;
use snap_core::monitor::LimitExceededFlag;

/// 모드에 따라 재시도 래퍼에 넣을 감싼기를 고름. 감싼기 종류가 달라 열거형으로 한 자리에 모음.
pub enum CorrectionPass {
    /// 자동 모드: 재요청 감싼기.
    Wrapped(CorrectionRetryClient<HttpTransport>),
    /// 그 밖 모드: 감싼기 없음(전송 그대로).
    Plain(HttpTransport),
}

impl Clone for CorrectionPass {
    /// 안쪽 전송·감싼기를 그대로 복사함. 감싼기 표시 손은 공유 손이라 복사만 함.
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
/// 끊기 표시 손은 감시-교정 배선과 함께 써야 재요청이 동작함.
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
/// 자동 모드는 재요청 감싼기로, 그 밖 모드는 전송 그대로 씀.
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

/// 자동 모드 교정 배선 감시체(`CorrectionWiring`)에 넘기는 전략 적용 콜백.
/// 상한 초과 표시가 서 있으면 거짓을 돌려 배선이 멈춤(알리고 중단).
#[must_use]
pub fn correction_handler(limit: Arc<LimitExceededFlag>) -> CorrectionHandler {
    Arc::new(move |_event: &CorrectionEvent| !limit.raised())
}
