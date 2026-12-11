//! 헬스 대기 시험. 시간 초과·취소·즉시 성공·404 통과·설정 키 경로를 모의 서버로 확인.

use std::path::Path;
use std::time::Duration;

use snap_core::config::config_from_str;
use snap_core::config::types::HttpSettings;
use snap_core::run::HealthError;
use snap_core::run::wait_until_healthy;

use crate::script::MockScript;
use crate::server::MockServer;
use tokio_util::sync::CancellationToken;

/// 헬스 200이 바로 오면 즉시 통과하는지 확인.
#[tokio::test]
async fn immediate_200_passes() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok().with_header("content-type", "text/plain"));
    let settings = HttpSettings {
        health_wait_seconds: 1.0,
        health_poll_seconds: 0.1,
        ..HttpSettings::default()
    };

    let result = wait_until_healthy(&server.base_url(), &settings, &CancellationToken::new()).await;

    assert!(result.is_ok(), "200이 바로 오면 즉시 통과: {result:?}");
    server.stop();
}

/// 헬스 경로가 없는 서버(404)는 즉시 통과하는지 확인.
#[tokio::test]
async fn missing_health_path_passes() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::with_status(404));
    let settings = HttpSettings {
        health_wait_seconds: 1.0,
        health_poll_seconds: 0.1,
        ..HttpSettings::default()
    };

    let result = wait_until_healthy(&server.base_url(), &settings, &CancellationToken::new()).await;

    assert!(result.is_ok(), "404는 헬스 없는 서버로 통과: {result:?}");
    server.stop();
}

/// 헬스가 시간 안에 200이 안 오면 시간 초과로 끝나는지 확인.
/// 401·503은 준비 중으로 봐도 통과하지 않는다.
#[tokio::test]
async fn timeout_when_never_200() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::with_status(401));
    for _ in 0..200 {
        server.enqueue(MockScript::with_status(503));
    }
    let settings = HttpSettings {
        health_wait_seconds: 0.2,
        health_poll_seconds: 0.05,
        connect_seconds: 0.1,
        ..HttpSettings::default()
    };

    let result = wait_until_healthy(&server.base_url(), &settings, &CancellationToken::new()).await;

    assert!(
        matches!(result, Err(HealthError::Timeout { .. })),
        "401·503만 있으면 시간 초과: {result:?}"
    );
    server.stop();
}

/// 취소를 받으면 즉시 취소로 끝나는지 확인.
/// 모의 서버 큐가 비면 404(통과)라, 503을 계속 넣어야 대기가 끊긴다.
#[tokio::test]
async fn cancel_stops_wait() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    for _ in 0..200 {
        server.enqueue(MockScript::with_status(503));
    }
    let settings = HttpSettings {
        health_wait_seconds: 10.0,
        health_poll_seconds: 0.1,
        ..HttpSettings::default()
    };
    let cancel = CancellationToken::new();
    let cancel_clone = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        cancel_clone.cancel();
    });

    let result = wait_until_healthy(&server.base_url(), &settings, &cancel).await;

    assert!(
        matches!(result, Err(HealthError::Cancelled)),
        "취소되면 즉시 취소로 끝남: {result:?}"
    );
    server.stop();
}

/// 설정에 헬스 시간이 들어가는지 확인.
#[test]
fn http_settings_read_health_keys() {
    let text = r#"{
  "http": {
    "health_wait_seconds": 45.0,
    "health_poll_seconds": 3.0
  }
}"#;
    #[allow(clippy::expect_used)]
    let config = config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses");

    assert_eq!(config.http.health_wait_seconds, 45.0);
    assert_eq!(config.http.health_poll_seconds, 3.0);
}
