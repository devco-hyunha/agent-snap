//! 세션 라우트 거부 상태 코드 변환 표 시험. 04-1 거부 상태→HTTP 상태 코드.

use snap_core::consts::server::SESSION_AUTH_STATUS;
use snap_core::consts::server::SESSION_BODY_FAILED_STATUS;
use snap_core::consts::server::SESSION_NOT_FOUND_STATUS;
use snap_core::consts::server::SESSION_READ_FAILED_STATUS;
use snap_core::consts::server::SESSION_SCOPE_STATUS;
use snap_core::server::session::rejection::Rejection;
use snap_core::server::session::rejection::status_of;

#[test]
fn auth_rejection_maps_to_401() {
    assert_eq!(status_of(Rejection::AuthRejected), SESSION_AUTH_STATUS);
    assert_eq!(SESSION_AUTH_STATUS, 401);
}

#[test]
fn scope_rejection_maps_to_403() {
    assert_eq!(status_of(Rejection::ScopeRejected), SESSION_SCOPE_STATUS);
    assert_eq!(SESSION_SCOPE_STATUS, 403);
}

#[test]
fn not_found_rejection_maps_to_404() {
    assert_eq!(status_of(Rejection::NotFound), SESSION_NOT_FOUND_STATUS);
    assert_eq!(SESSION_NOT_FOUND_STATUS, 404);
}

#[test]
fn body_rejection_maps_to_400() {
    assert_eq!(
        status_of(Rejection::BodyRejected),
        SESSION_BODY_FAILED_STATUS
    );
    assert_eq!(SESSION_BODY_FAILED_STATUS, 400);
}

#[test]
fn read_failed_rejection_maps_to_500() {
    assert_eq!(status_of(Rejection::ReadFailed), SESSION_READ_FAILED_STATUS);
    assert_eq!(SESSION_READ_FAILED_STATUS, 500);
}
