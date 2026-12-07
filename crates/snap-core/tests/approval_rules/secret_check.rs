//! 규칙 저장 비밀 조각 검사 시험. 저장 거부와 조각 판별을 확인한다.

use super::materials::Store;
use super::materials::row;
use snap_core::tools::RuleStoreError;
use snap_core::tools::has_secret_fragment;
use snap_core::tools::save_rules;

/// 비밀 조각이 든 규칙은 저장을 거부하고 아무것도 쓰지 않는다.
#[test]
fn secret_fragment_rule_is_rejected() {
    let store = Store::new();
    let secret = row("실행", "sk-proj-abcdefghij1234567890", "allow");

    let result = save_rules(&store.dir, &[secret]);

    assert_eq!(
        result,
        Err(RuleStoreError::SecretRejected),
        "secret rule rejected"
    );
    assert!(store.read().is_empty(), "nothing is written on rejection");
}

/// 긴 무작위 조각(글자 16 이상 + 숫자·영문 혼입)도 거부한다.
#[test]
fn long_mixed_token_is_rejected() {
    assert!(
        has_secret_fragment("토큰 abcdefghij1234567890"),
        "long mixed token is a secret fragment"
    );
    assert!(
        !has_secret_fragment("git push origin main"),
        "normal command pattern is not a secret"
    );
}

/// `sk-`·`Bearer`·`PGPASSWORD=`·`sshpass -p` 계열 접두를 거부한다.
#[test]
fn secret_markers_are_detected() {
    assert!(has_secret_fragment("sk-live-000"), "sk- prefix is a secret");
    assert!(
        has_secret_fragment("Authorization: Bearer 토큰"),
        "Bearer marker is a secret"
    );
    assert!(
        has_secret_fragment("PGPASSWORD=비밀"),
        "PGPASSWORD= is a secret"
    );
    assert!(
        has_secret_fragment("sshpass -p 비밀 git"),
        "sshpass -p is a secret"
    );
}

/// 짧은 숫자만 섞인 조각과 짧은 접두는 비밀이 아니다.
#[test]
fn short_or_digit_only_chunks_pass() {
    assert!(
        !has_secret_fragment("git 1234567890123456"),
        "digit-only chunk is not a secret"
    );
    assert!(!has_secret_fragment("abcd"), "short chunk is not a secret");
}
