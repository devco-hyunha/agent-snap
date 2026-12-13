//! Bearer 헤더 해석 시험. 접두·토큰 추출·판정.
use snap_core::server::auth::check::TokenDecision;
use snap_core::server::auth::header::bearer_decision;
use snap_core::server::auth::header::bearer_token;

#[test]
fn extracts_token_after_bearer_scheme() {
    let got = bearer_token("Bearer my-token").expect("test parses bearer header");

    assert_eq!(got, "my-token");
}

#[test]
fn multiple_spaces_after_scheme_are_trimmed() {
    let got = bearer_token("Bearer    my-token").expect("test parses bearer header");

    assert_eq!(got, "my-token", "extra spaces before token are trimmed");
}

#[test]
fn wrong_scheme_has_no_token() {
    let got = bearer_token("Basic dXNlcjpwYXNz");

    assert!(got.is_none(), "non-bearer scheme is not accepted");
}

#[test]
fn empty_token_is_no_token() {
    let got = bearer_token("Bearer ");

    assert!(got.is_none(), "empty token is rejected");
}

#[test]
fn decision_allows_matching_token() {
    let got = bearer_decision(Some("Bearer right-token"), "right-token");

    assert_eq!(got, TokenDecision::Allow);
}

#[test]
fn decision_rejects_mismatched_token() {
    let got = bearer_decision(Some("Bearer wrong-token"), "right-token");

    assert_eq!(got, TokenDecision::Reject);
}

#[test]
fn missing_header_rejects() {
    let got = bearer_decision(None, "expected-token");

    assert_eq!(got, TokenDecision::Reject);
}
