//! interrupt 라우트 거부 구분과 HTTP 상태 코드 표. interrupt 응답 상태를 상태 코드로 옮김.

use crate::consts::server::INTERRUPT_STORE_FAILED_STATUS;
use crate::consts::server::SESSION_AUTH_STATUS;
use crate::consts::server::SESSION_NOT_FOUND_STATUS;
use crate::consts::server::SESSION_SCOPE_STATUS;
use crate::server::session::interrupt_types::InterruptRejection;

/// 거부 구분별 HTTP 상태 코드. 변환 표의 코드 쪽 정본.
#[must_use]
pub const fn status_of(rejection: InterruptRejection) -> u16 {
    match rejection {
        InterruptRejection::AuthRejected => SESSION_AUTH_STATUS,
        InterruptRejection::ScopeRejected => SESSION_SCOPE_STATUS,
        InterruptRejection::NotFound => SESSION_NOT_FOUND_STATUS,
        InterruptRejection::StoreFailed => INTERRUPT_STORE_FAILED_STATUS,
    }
}
