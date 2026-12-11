//! 헬스 주소 조립 시험. `ensure_v1` 경유 `/v1/health` 단정.

use snap_core::llm::health_url;

/// `/v1`이 있을 때와 없을 때 모두 `/v1/health` 한 번만 붙는지 확인.
#[test]
fn health_url_has_single_v1_health() {
    assert_eq!(
        health_url("http://127.0.0.1:1234/v1"),
        "http://127.0.0.1:1234/v1/health"
    );
    assert_eq!(
        health_url("http://127.0.0.1:1234"),
        "http://127.0.0.1:1234/v1/health"
    );
}
