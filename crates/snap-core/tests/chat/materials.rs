//! 대화형 시험용 전송 시간 값. 루프 시험 재료(`tests/agent/loop/materials`)와 같은 값.

use std::time::Duration;

use snap_core::llm::TransportTimings;

/// 시험용 넉넉한 전송 시간 값.
pub(crate) const TEST_TIMINGS: TransportTimings = TransportTimings {
    connect: Duration::from_millis(500),
    header_wait: Duration::from_secs(5),
    stream_idle: Duration::from_secs(5),
};
