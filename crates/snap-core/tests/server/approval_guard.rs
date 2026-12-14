//! 승인 라우트 토큰 가드 시험. 승인 라우트가 직접 부르는 세션 라우트 가드(`session::guard`)를 검증한다.

use snap_core::config::SecretString;
use snap_core::server::session::guard::check_token;
use snap_core::server::session::rejection::Rejection;

const TOKEN: &str = "approval-guard-token";

fn secret() -> SecretString {
    SecretString::new(TOKEN.to_owned())
}

#[test]
fn check_token_rejects_without_header() {
    let outcome = check_token(None, &secret());

    // 승인 라우트는 이 거부를 승인 쪽 거부 하나로 바꾼다(그 변환은 라우트 시험이 확인).
    assert_eq!(outcome, Err(Rejection::AuthRejected));
}

#[test]
fn check_token_rejects_wrong_token() {
    let outcome = check_token(Some("Bearer wrong"), &secret());

    assert_eq!(outcome, Err(Rejection::AuthRejected));
}

#[test]
fn check_token_rejects_bare_value_without_scheme() {
    // 접두어 없는 값은 헤더 형식이 아니므로 거부.
    let outcome = check_token(Some(TOKEN), &secret());

    assert_eq!(outcome, Err(Rejection::AuthRejected));
}

#[test]
fn check_token_passes_matching_bearer_header() {
    let outcome = check_token(Some("Bearer approval-guard-token"), &secret());

    assert!(outcome.is_ok());
}
