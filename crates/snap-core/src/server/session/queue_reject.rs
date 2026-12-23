//! 지시 라우트 거부 구분과 HTTP 상태 코드 표. 지시 응답 상태를 상태 코드로 옮김.

use crate::consts::server::QUEUE_FULL_STATUS;
use crate::consts::server::SESSION_AUTH_STATUS;
use crate::consts::server::SESSION_BODY_FAILED_STATUS;
use crate::consts::server::SESSION_NOT_FOUND_STATUS;
use crate::consts::server::SESSION_READ_FAILED_STATUS;
use crate::consts::server::SESSION_SCOPE_STATUS;
use crate::server::session::queue_types::QueueRejection;

/// 거부 구분별 HTTP 상태 코드. 변환 표의 코드 쪽 정본.
#[must_use]
pub const fn status_of(rejection: QueueRejection) -> u16 {
    match rejection {
        QueueRejection::AuthRejected => SESSION_AUTH_STATUS,
        QueueRejection::ScopeRejected => SESSION_SCOPE_STATUS,
        QueueRejection::NotFound => SESSION_NOT_FOUND_STATUS,
        QueueRejection::BodyRejected => SESSION_BODY_FAILED_STATUS,
        QueueRejection::QueueFull => QUEUE_FULL_STATUS,
        QueueRejection::BoardFailed => SESSION_READ_FAILED_STATUS,
    }
}
