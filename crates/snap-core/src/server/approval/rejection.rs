//! 승인 라우트 거부 구분과 HTTP 상태 코드 표. 승인 쪽 거부 상태를 상태 코드로 옮김.

use crate::consts::server::APPROVAL_BODY_FAILED_STATUS;
use crate::consts::server::APPROVAL_DECIDED_STATUS;
use crate::consts::server::APPROVAL_NOT_FOUND_STATUS;
use crate::consts::server::SESSION_AUTH_STATUS;
use crate::consts::server::SESSION_SCOPE_STATUS;
use crate::server::approval::types::ApprovalRejection;

/// 거부 구분별 HTTP 상태 코드. 변환 표의 코드 쪽 정본.
#[must_use]
pub const fn status_of(rejection: ApprovalRejection) -> u16 {
    match rejection {
        ApprovalRejection::AuthRejected => SESSION_AUTH_STATUS,
        ApprovalRejection::ScopeRejected => SESSION_SCOPE_STATUS,
        ApprovalRejection::NotFound => APPROVAL_NOT_FOUND_STATUS,
        ApprovalRejection::BodyRejected => APPROVAL_BODY_FAILED_STATUS,
        ApprovalRejection::AlreadyDecided => APPROVAL_DECIDED_STATUS,
    }
}
