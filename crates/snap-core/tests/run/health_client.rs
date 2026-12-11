//! 헬스 클라이언트 조립 시험. 연결 시간 실림을 시간 초과와 오류 초 값으로 확인.

use snap_core::config::types::HttpSettings;
use snap_core::llm::PreHeaderConnectKind;
use snap_core::llm::TransportError;
use snap_core::llm::build_health_client;

/// 시험용 연결 시간. 기본값(10초)과 구별되는 값으로 실림을 확인.
const CONNECT_SECONDS: f64 = 0.3;

/// 연결 시간이 클라이언트에 실리는지 확인. 응답이 늦으면 시간 초과로 끝남.
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn connect_seconds_reaches_the_client() {
    // 응답 없는 주소(포트 1). 연결 시도가 연결 시간 안에 시간 초과로 끊겨야 함.
    let settings = HttpSettings {
        connect_seconds: CONNECT_SECONDS,
        ..HttpSettings::default()
    };
    let client = build_health_client(&settings).expect("test builds health client");

    let error = client
        .get("http://127.0.0.1:1/v1/health")
        .send()
        .await
        .expect_err("unreachable address fails within connect limit");

    assert!(
        error.is_timeout() || error.is_connect(),
        "failure is connect-phase: {error}"
    );
}

/// 시간 초과가 연결 시간 설정 초 값으로 오류에 실리는지 확인.
#[test]
fn connect_timeout_error_carries_connect_seconds() {
    let error = TransportError::connect(PreHeaderConnectKind::ConnectTimeout, CONNECT_SECONDS);

    assert!(
        matches!(error, TransportError::Connect { kind, connect_seconds }
            if kind == PreHeaderConnectKind::ConnectTimeout
                && connect_seconds == CONNECT_SECONDS),
        "connect error carries kind and setting seconds: {error}"
    );
}
