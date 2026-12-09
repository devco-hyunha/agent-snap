//! 진단 시간 상한 확인 시험. 상한 값과 거부 문구가 어긋나지 않는지 확인.
//!
//! 침묵 서버 기동까지 가는 실초과 경로는 외부 서버 기동이라 여기선 상수·문구 확인만 맡음.
//! 시간 상한을 쓰는 코드는 `lsp/client.rs`의 `diagnostics_for_file` 하나이고
//! 초과 시 `timeout` 사유 코드로 거부되며, 이 문구가 그 거부 결과에 붙음.

use std::time::Duration;

use snap_core::consts::symbol::SYMBOL_DIAGNOSTICS_TIMEOUT_SECONDS;
use snap_core::locale::symbol::SYMBOL_DIAGNOSTICS_TIMEOUT;

/// 시간 상한이 대기 시간으로 환산될 때 0이 아닌지 확인.
#[test]
fn timeout_constant_converts_to_nonzero_duration() {
    let duration = Duration::from_secs(SYMBOL_DIAGNOSTICS_TIMEOUT_SECONDS);
    assert!(
        !duration.is_zero(),
        "time limit converts to a non-zero wait duration"
    );
}

/// 시간 초과 거부 문구가 비어 있지 않은지 확인.
#[test]
fn timeout_failure_message_is_not_empty() {
    assert!(
        !SYMBOL_DIAGNOSTICS_TIMEOUT.is_empty(),
        "timeout failure has a user-facing message"
    );
}
