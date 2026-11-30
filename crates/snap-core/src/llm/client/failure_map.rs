//! 전송 오류를 재시도 판단 입력으로 옮김.

use crate::llm::FailureInput;
use crate::llm::client::error::TransportError;

/// 헤더 전 연결·헤더 대기 초과·HTTP 상태만 판단 입력으로 옮김.
/// 그 밖의 전송 오류는 `None`.
pub const fn map_failure(error: &TransportError) -> Option<FailureInput> {
    match error {
        TransportError::Connect { kind, .. } => Some(FailureInput::PreHeaderConnect(*kind)),
        TransportError::HeaderWait { .. } => Some(FailureInput::HeaderWaitTimeout),
        TransportError::Status { status, .. } => Some(FailureInput::Status(*status)),
        TransportError::Idle { .. }
        | TransportError::StreamRead { .. }
        | TransportError::Stream(_)
        | TransportError::Cancelled
        | TransportError::Closed => None,
    }
}
