//! 바인딩별 인증 정책 시험. 루프백 판정·외부 허용·거부·토큰 강제.
use snap_core::server::auth::policy::BindPolicy;
use snap_core::server::auth::policy::BindPolicyError;
use snap_core::server::auth::policy::bind_policy;
use snap_core::server::auth::policy::requires_token;

#[test]
fn loopback_ipv4_is_loopback_policy() {
    let got = bind_policy("127.0.0.1", false).expect("test accepts loopback address");

    assert_eq!(got, BindPolicy::Loopback);
    assert!(
        !requires_token(got),
        "loopback does not force external token rule"
    );
}

#[test]
fn loopback_ipv6_is_loopback_policy() {
    let got = bind_policy("::1", false).expect("test accepts loopback address");

    assert_eq!(got, BindPolicy::Loopback);
}

#[test]
fn external_with_toggle_on_is_external_policy() {
    let got = bind_policy("0.0.0.0", true).expect("test accepts external binding with toggle");

    assert_eq!(got, BindPolicy::External);
    assert!(requires_token(got), "external binding forces token");
}

#[test]
fn external_with_toggle_off_is_rejected() {
    let got = bind_policy("0.0.0.0", false).expect_err("test expects external binding rejection");

    assert_eq!(got, BindPolicyError::ExternalNotAllowed);
}

#[test]
fn unparsable_address_is_rejected() {
    let got =
        bind_policy("not-an-address", true).expect_err("test expects unparsable address rejection");

    assert_eq!(got, BindPolicyError::UnparsableAddress);
}
