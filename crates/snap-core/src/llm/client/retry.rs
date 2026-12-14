//! 안쪽 클라이언트를 감싸는 재시도 래퍼.
//! 열기 루프·대기·판단은 `run`·`backoff`·`decision`.

use std::future::Future;
use std::pin::Pin;

use tokio_util::sync::CancellationToken;

use crate::llm::ChatRequest;
use crate::llm::TransportError;
use crate::llm::client::run::open_with_retry;
use crate::llm::client::traits::LlmClient;
use crate::llm::retry::RandomSource;
use crate::llm::retry::RetrySettings;

/// 안쪽 클라이언트를 감싸는 재시도 래퍼.
/// 난수원은 생성 때 받은 값만 쓰고 열기마다 새로 만들지 않음.
#[derive(Clone, Debug)]
pub struct RetryClient<Inner, Rng> {
    /// 재시도 전에 여는 안쪽 클라이언트.
    inner: Inner,

    /// 판단이 받는 재시도 설정.
    settings: RetrySettings,

    /// 백오프가 뽑는 난수원.
    rng: Rng,
}

impl<Inner, Rng> RetryClient<Inner, Rng> {
    /// 안쪽 클라이언트·판단 설정·난수원으로 재시도 래퍼 만들기.
    pub const fn new(inner: Inner, settings: RetrySettings, rng: Rng) -> Self {
        Self {
            inner,
            settings,
            rng,
        }
    }

    /// 안쪽 클라이언트를 갈아 끼운 재시도 래퍼. 표시 훅 같은 열기 전 변형에 씀.
    #[must_use]
    pub fn with_inner<Inner2>(self, inner: Inner2) -> RetryClient<Inner2, Rng> {
        RetryClient {
            inner,
            settings: self.settings,
            rng: self.rng,
        }
    }

    /// 안쪽 클라이언트를 읽음. 표시 훅 같은 열기 전 변형 조립에 씀.
    #[must_use]
    pub const fn inner(&self) -> &Inner {
        &self.inner
    }
}

impl<Inner, Rng> LlmClient for RetryClient<Inner, Rng>
where
    Inner: LlmClient + Clone + Send + Sync + 'static,
    Inner::Receiver: Send,
    for<'a> Inner::Open<'a>: Send,
    Rng: RandomSource + Clone + Send + 'static,
{
    type Open<'a> =
        Pin<Box<dyn Future<Output = Result<Inner::Receiver, TransportError>> + Send + 'a>>;

    type Receiver = Inner::Receiver;

    fn open(&self, request: &ChatRequest, cancel: CancellationToken) -> Self::Open<'_> {
        let inner = self.inner.clone();
        let rng = self.rng.clone();
        let request = request.clone();
        Box::pin(open_with_retry(inner, self.settings, rng, request, cancel))
    }
}
