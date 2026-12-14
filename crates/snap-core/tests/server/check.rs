//! 토큰 판정 시험. 일치·불일치·빈 값·길이 차이를 파일 하나로.
use snap_core::server::auth::check::TokenDecision;
use snap_core::server::auth::check::token_decision;

#[test]
fn matching_token_allows() {
    let got = token_decision("same-token", "same-token");

    assert_eq!(got, TokenDecision::Allow);
}

#[test]
fn different_token_rejects() {
    let got = token_decision("wrong-token", "right-token");

    assert_eq!(got, TokenDecision::Reject);
}

#[test]
fn empty_received_rejects() {
    let got = token_decision("", "expected-token");

    assert_eq!(got, TokenDecision::Reject);
}

#[test]
fn different_length_rejects() {
    let got = token_decision("short", "longer-token");

    assert_eq!(got, TokenDecision::Reject);
}

#[test]
fn single_byte_difference_rejects() {
    let got = token_decision("token-a", "token-b");

    assert_eq!(got, TokenDecision::Reject);
}
