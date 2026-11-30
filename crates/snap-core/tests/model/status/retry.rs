//! 목록 HTTP 오류 재시도 규칙 시험. 후보만 재시도. 비후보는 시도 한 번.

use crate::materials::SETTINGS;
use crate::server::MockServer;
use crate::status::materials::assert_status;
use crate::status::materials::enqueue_status;
use crate::status::materials::status_of;

/// 429는 재시도 후보라 시도가 늘어남.
#[tokio::test]
#[allow(clippy::unwrap_used)]
async fn models_status_429_retries() {
    let server = MockServer::start().await.unwrap();
    let attempts = usize::try_from(SETTINGS.max_retries + 2).unwrap_or(usize::MAX);
    enqueue_status(&server, 429, attempts);

    let error = status_of(&server).await;

    assert_eq!(
        server.requests().len(),
        attempts,
        "429 is a retry candidate"
    );
    assert_status(&error, 429);

    server.stop();
}

/// 500은 재시도 후보. 501은 후보가 아니라 시도를 한 번만 열음.
#[tokio::test]
#[allow(clippy::unwrap_used)]
async fn models_status_only_candidates_retries() {
    for (status, attempts) in [(500_u16, 3_usize), (501_u16, 1_usize)] {
        let server = MockServer::start().await.unwrap();
        enqueue_status(&server, status, attempts);

        let error = status_of(&server).await;

        assert_eq!(
            server.requests().len(),
            attempts,
            "status {status} runs {attempts} attempts"
        );
        assert_status(&error, status);

        server.stop();
    }
}
