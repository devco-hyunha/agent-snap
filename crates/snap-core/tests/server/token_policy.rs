//! 토큰 수명 정책 시험. 고정 토큰 읽기, 시작마다 재발급, 전 세션 무효화 판정.

use snap_core::consts::auth::AUTH_TOKEN_KEY;
use snap_core::server::auth::policy::BindPolicy;
use snap_core::server::listener::TokenPolicy;
use snap_core::server::listener::TokenPolicyError;

use crate::materials::config_dir;

/// 고정 모드: 자격 파일에서 읽어온 그대로 씀.
#[test]
fn fixed_mode_reads_token_from_credentials() {
    let dir = config_dir();
    dir.write_credentials(&format!(r#"{{ "{AUTH_TOKEN_KEY}" : "tok-1" }}"#));

    let policy =
        TokenPolicy::new(BindPolicy::Loopback, false, dir.path()).expect("test reads fixed token");

    assert!(policy.has_token());
}

/// 루프백 정책(결정 75): 토큰이 없으면 정책 확인에서 거부.
#[test]
fn missing_token_is_refused_by_checked() {
    let got = TokenPolicy::new(BindPolicy::Loopback, false, config_dir().path())
        .expect_err("test expects refusal");

    assert_eq!(got, TokenPolicyError::CredentialFailed);
}

/// 재발급 모드: 자격 파일 없이도 시작마다 새 난수 토큰.
#[test]
fn rotate_mode_ignores_credentials() {
    let dir = config_dir();

    let policy =
        TokenPolicy::new(BindPolicy::Loopback, true, dir.path()).expect("test rotates token");

    assert!(policy.has_token());
    assert_eq!(
        policy.token().expose().len(),
        snap_core::server::listener::token::TOKEN_HEX_BYTES * 2
    );
}

/// 시작마다 토큰이 다름: 재발급 모드 두 번 점화는 서로 다른 토큰.
#[test]
fn rotate_mode_makes_different_tokens_each_start() {
    let first = TokenPolicy::new(BindPolicy::Loopback, true, config_dir().path())
        .expect("test rotates token");
    let second = TokenPolicy::new(BindPolicy::Loopback, true, config_dir().path())
        .expect("test rotates token");

    assert_ne!(first.token(), second.token(), "each start gets a new token");
}

/// 토큰을 바꾸면 전 세션 무효화: 예전 토큰은 새 정책에서 거부됨(결정 75).
#[test]
fn changing_token_invalidates_old_sessions() {
    let new = TokenPolicy::with_token(snap_core::config::SecretString::new("new".to_owned()));

    // 새 토큰으로 판정하면 예전 토큰 값은 거부다.
    let old_refused = snap_core::server::auth::check::token_decision("old", new.token().expose());

    assert_eq!(
        old_refused,
        snap_core::server::auth::check::TokenDecision::Reject
    );
}

/// 외부 바인딩+재발급 모드: 토큰이 항상 있어 시작 거부되지 않음.
#[test]
fn external_with_rotate_mode_starts() {
    let policy = TokenPolicy::new(BindPolicy::External, true, config_dir().path())
        .expect("test rotates token for external bind");

    assert!(policy.has_token());
}
