//! 모델 목록 조회. 재시도·전송·형식 파싱을 이음.
//! `data` 규칙은 `format`, 전송은 `open`, 재시도 판단은 `run`.

use crate::config::secret_string::SecretString;
use crate::llm::client::decision::open_decision;
use crate::llm::client::model::attempt::ModelsAttempt;
use crate::llm::client::model::error::ModelsError;
use crate::llm::client::run::retry_loop;
use crate::llm::client::timings::TransportTimings;
use crate::llm::retry::RandomSource;
use crate::llm::retry::RetryDecision;
use crate::llm::retry::RetrySettings;
use tokio_util::sync::CancellationToken;

/// 엔드포인트로 모델 목록을 읽어 `data`의 문자열 `id`만 돌림.
/// 서버 HTTP 오류는 전송 오류·가리기를 거치고 재시도 후보만 다시 시도.
pub async fn list_models<Rng>(
    base_url: &str,
    key: Option<&SecretString>,
    timings: &TransportTimings,
    settings: &RetrySettings,
    rng: Rng,
    cancel: &CancellationToken,
) -> Result<Vec<String>, ModelsError>
where
    Rng: RandomSource,
{
    let attempt = ModelsAttempt {
        base_url: base_url.to_owned(),
        key: key.cloned(),
        timings: *timings,
        cancel: cancel.clone(),
    };
    let open = || attempt.open();
    retry_loop(open, models_decision, *settings, rng, cancel).await
}

/// 전송 오류만 재시도 판단 입력으로 옮김. 형식 오류는 `None`.
fn models_decision<Rng>(
    error: &ModelsError,
    attempt: u64,
    settings: &RetrySettings,
    rng: &mut Rng,
) -> Option<RetryDecision>
where
    Rng: RandomSource,
{
    let ModelsError::Transport(transport) = error else {
        return None;
    };
    open_decision(transport, attempt, settings, rng)
}
