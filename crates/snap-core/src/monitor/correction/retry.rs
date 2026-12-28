//! 재요청 감싼기. 끊기 표시가 서면 첫 스트림을 끊고 깨끗한 접두로 새 요청을 보냄.
//! 상한 초과로 콜백이 거짓을 돌리면 재요청 없이 첫 결과를 그대로 반환.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use crate::config::MonitorStrategySettings;
use crate::llm::ChatRequest;
use crate::llm::LlmClient;
use crate::llm::TransportError;
use crate::monitor::correction::events::BreakFlagHandle;
use crate::monitor::correction::limit::LimitExceededFlag;
use crate::monitor::correction::reissue::ReissueRequest;
use crate::monitor::correction::reissue::reissue_request;
use crate::monitor::task_sync::MonitorSync;

/// 재요청 클라이언트를 감싸는 감싼기. 끊기 표시가 서면 잘린 접두로 새 요청을 한 번 더 보냄.
/// 상한 초과 표시가 서 있으면 재요청하지 않음(상한 정본은 설정 `correction_max_attempts`).
pub struct CorrectionRetryClient<C> {
    /// 재요청을 보낼 안쪽 클라이언트.
    inner: C,

    /// 감지 끊기 표시(공유 손). 감시-교정 배선이 세우고 이 감싼기가 읽음.
    break_flag: BreakFlagHandle,

    /// 재시도 상한 초과 표시(공유 손). 감시-교정 배선이 세우고 이 감싼기가 함께 읽음.
    limit: Arc<LimitExceededFlag>,

    /// 범주별 전략 설정. 재요청 요청 재조립에 씀.
    strategy: MonitorStrategySettings,

    /// 첫 열기 직후 보낸 델타 처리를 마칠 때까지 기다리는 동기화 손.
    sync: Option<MonitorSync>,
}

impl<C> CorrectionRetryClient<C> {
    /// 안쪽 클라이언트·끊기 표시 손·상한 초과 표시 손·전략 설정으로 감싼기를 만듦.
    #[must_use]
    pub const fn new(
        inner: C,
        break_flag: BreakFlagHandle,
        limit: Arc<LimitExceededFlag>,
        strategy: MonitorStrategySettings,
    ) -> Self {
        Self {
            inner,
            break_flag,
            limit,
            strategy,
            sync: None,
        }
    }

    /// 감시 태스크 처리 완료 동기화 손을 함께 붙임.
    #[must_use]
    pub fn with_sync(mut self, sync: MonitorSync) -> Self {
        self.sync = Some(sync);
        self
    }
}

impl<C: Clone> Clone for CorrectionRetryClient<C> {
    /// 안쪽 클라이언트와 끊기 표시 손·상한 초과 표시 손·전략 설정을 그대로 복사함.
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            break_flag: Arc::clone(&self.break_flag),
            limit: Arc::clone(&self.limit),
            strategy: self.strategy.clone(),
            sync: self.sync.clone(),
        }
    }
}

impl<C> LlmClient for CorrectionRetryClient<C>
where
    C: LlmClient + Clone + Send + Sync + 'static,
    C::Receiver: Send,
    for<'a> C::Open<'a>: Send,
{
    type Open<'a> = Pin<Box<dyn Future<Output = Result<C::Receiver, TransportError>> + Send + 'a>>;

    type Receiver = C::Receiver;

    /// 요청을 보내고 끊기 표시가 서면 끊고 이어 쓰기 요청을 한 번 더 보냄. 스트림 도중 감시는 토큰 취소로 끊음.
    /// 상한 초과 표시가 서 있으면 재요청하지 않음(알리고 중단이 정본 동작).
    fn open(&self, request: &ChatRequest, cancel: CancellationToken) -> Self::Open<'_> {
        let inner = self.inner.clone();
        let request = request.clone();
        let limit = Arc::clone(&self.limit);
        let break_flag = Arc::clone(&self.break_flag);
        let strategy = self.strategy.clone();
        let sync = self.sync.clone();
        Box::pin(async move {
            // 첫 열기 전용 자식 토큰: 감시 취소가 바깥 토큰까지 끄지 않게 분리(바깥 취소는 아래로 전파됨).
            let first_cancel = cancel.child_token();
            // 표시가 이미 선 상태면 첫 열기를 끊지 않는다(이전 감지: 열기 후 표시 확인 경로가 맡음).
            // 표시 없는 상태에서 열기면 실시간 끊기 감시 태스크를 띄움.
            let _watcher = if break_flag.raised() {
                None
            } else {
                let watch_cancel = first_cancel.clone();
                let watch_flag = Arc::clone(&break_flag);
                Some(AbortOnDrop(tokio::spawn(async move {
                    // 스트림이 끝날 때까지 10ms 주기로 대기하며 감시 표시가 서면 첫 열기 토큰 취소.
                    loop {
                        if watch_flag.raised() {
                            watch_cancel.cancel();
                            return;
                        }
                        tokio::select! {
                            () = watch_cancel.cancelled() => return,
                            () = tokio::time::sleep(std::time::Duration::from_millis(10)) => {}
                        }
                    }
                })))
            };
            // 첫 열기: 감시로 인한 취소는 재요청 경로로 보내고, 그 밖 실패는 그대로 내보냄.
            let first_result = inner.open(&request, first_cancel).await;
            drop(_watcher);
            // 첫 열기를 끝낸 뒤, 감시 취소가 먼저 났는지 먼저 본다(첫 열기 도중 감지 경로).
            // 감시가 표시를 세우고 첫 열기 토큰을 취소했으면 첫 결과 버리고 재요청.
            // 재시도 판단을 위해 표시를 아직 내리지 않고, 재요청 경로가 표시를 읽도록 남김.
            if let Err(TransportError::Cancelled) = first_result
                && break_flag.raised()
            {
                return reissue_after_cancel(
                    &inner,
                    &request,
                    &limit,
                    &break_flag,
                    &strategy,
                    &cancel,
                )
                .await;
            }
            let first = match first_result {
                Ok(receiver) => receiver,
                // 감시 표시가 없는 취소(호출자 취소)는 그대로 내보냄.
                Err(error) => return Err(error),
            };
            // 첫 열기가 끝난 뒤, 이미 보낸 델타 사본 처리를 마치고 끊기 표시를 확인함.
            if let Some(sync) = &sync {
                sync.wait_caught_up().await;
            }
            if let Some(hit) = break_flag.hit() {
                // 상한 초과 표시가 서 있으면 재요청하지 않음(상한 한 곳 판정).
                if limit.raised() {
                    return Ok(first);
                }
                // 끊기: 첫 수신자 결과는 버리고 잘린 접두로 새 요청을 보냄.
                let material = ReissueRequest {
                    base: request.clone(),
                    hit,
                    strategy: strategy.clone(),
                };
                let reissued = reissue_request(&material);
                return inner.open(&reissued, cancel).await;
            }
            // 표시가 없으면 첫 결과 그대로.
            Ok(first)
        })
    }
}

/// Future 드롭·패닉·정상 종료 시 감시 태스크를 반드시 중단하는 가드.
struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// 감시 취소 뒤 재요청을 보냄. 상한 초과 표시가 서 있지 않으면 재요청, 서 있으면 취소 오류를 반환.
async fn reissue_after_cancel<C>(
    inner: &C,
    request: &ChatRequest,
    limit: &LimitExceededFlag,
    break_flag: &BreakFlagHandle,
    strategy: &MonitorStrategySettings,
    cancel: &CancellationToken,
) -> Result<C::Receiver, TransportError>
where
    C: LlmClient + ?Sized,
{
    let Some(hit) = break_flag.hit() else {
        // 표시가 내렸다는 건 감시가 취소하지 않았다는 뜻. 취소 오류를 반환.
        return Err(TransportError::Cancelled);
    };
    // 상한 초과 표시가 서 있으면 재요청하지 않음(상한 한 곳 판정).
    if limit.raised() {
        return Err(TransportError::Cancelled);
    }
    let material = ReissueRequest {
        base: request.clone(),
        hit,
        strategy: strategy.clone(),
    };
    let reissued = reissue_request(&material);
    inner.open(&reissued, cancel.clone()).await
}
