//! 재시도 루프. 재시도 판단이면 대기 뒤 같은 작업을 재개.
//! 헤더 이후 실패는 판단에 넣지 않음. 채팅·모델 목록이 같은 루프를 씀.

use std::future::Future;

use crate::llm::ChatRequest;
use crate::llm::TransportError;
use crate::llm::client::backoff::wait_backoff;
use crate::llm::client::decision::open_decision;
use crate::llm::client::traits::LlmClient;
use crate::llm::retry::RandomSource;
use crate::llm::retry::RetryDecision;
use crate::llm::retry::RetrySettings;
use tokio_util::sync::CancellationToken;

/// 첫 요청의 시도 번호.
const FIRST_ATTEMPT: u64 = 1;

/// 채팅 요청 열기를 재시도 루프에 넣음.
/// 포기면 안쪽 오류를 그대로 돌림.
pub(super) async fn open_with_retry<Inner, Rng>(
    inner: Inner,
    settings: RetrySettings,
    rng: Rng,
    request: ChatRequest,
    cancel: CancellationToken,
) -> Result<Inner::Receiver, TransportError>
where
    Inner: LlmClient,
    Inner::Receiver: Send,
    Rng: RandomSource,
{
    let open = || inner.open(&request, cancel.clone());
    retry_loop(open, open_decision, settings, rng, &cancel).await
}

/// 열기 실패 뒤 재시도 판단으로 대기·재개 또는 포기를 고름.
/// 판단이 `None`이거나 포기면 안쪽 오류를 그대로 돌림.
pub(super) async fn retry_loop<T, E, Open, Fut, Decide, Rng>(
    mut open: Open,
    mut decide: Decide,
    settings: RetrySettings,
    mut rng: Rng,
    cancel: &CancellationToken,
) -> Result<T, E>
where
    Open: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    Decide: FnMut(&E, u64, &RetrySettings, &mut Rng) -> Option<RetryDecision>,
    Rng: RandomSource,
    E: From<TransportError>,
{
    let mut attempt = FIRST_ATTEMPT;
    loop {
        match open().await {
            Ok(value) => return Ok(value),
            Err(error) => {
                let Some(decision) = decide(&error, attempt, &settings, &mut rng) else {
                    return Err(error);
                };
                match decision {
                    RetryDecision::Wait { wait } => {
                        attempt = next_attempt(attempt);
                        wait_backoff(wait, cancel).await?;
                    }
                    RetryDecision::GiveUp { .. } => return Err(error),
                }
            }
        }
    }
}

/// 시도 번호를 한 칸 올림.
const fn next_attempt(attempt: u64) -> u64 {
    attempt + 1
}
