//! 세션 라우트 가드 시험. 토큰 인증 거부와 접근 범위 거부(결정 69 계승).

use snap_core::config::SecretString;
use snap_core::server::session::guard::check_scope;
use snap_core::server::session::guard::check_token;
use snap_core::server::session::rejection::Rejection;
use snap_core::session::append_turn;

use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "guard-token";

fn token() -> SecretString {
    SecretString::new(TOKEN.to_owned())
}

#[test]
fn matching_header_passes_token_check() {
    let got = check_token(Some("Bearer guard-token"), &token());

    assert!(got.is_ok(), "matching token passes");
}

#[test]
fn wrong_header_is_auth_rejected() {
    let got =
        check_token(Some("Bearer wrong-token"), &token()).expect_err("test expects rejection");

    assert_eq!(got, Rejection::AuthRejected);
}

#[test]
fn missing_header_is_auth_rejected() {
    let got = check_token(None, &token()).expect_err("test expects rejection");

    assert_eq!(got, Rejection::AuthRejected, "loopback also requires token");
}

#[test]
fn existing_session_passes_scope_check() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-a", &turn(1, "질문", "답변")).expect("append succeeds");

    let got = check_scope(workspace.dir(), "sess-a");

    assert!(got.is_ok(), "existing session passes scope check");
}

#[test]
fn traversal_id_is_scope_rejected() {
    let workspace = workspace();

    let got =
        check_scope(workspace.dir(), "../other/sess").expect_err("test expects scope rejection");

    assert_eq!(got, Rejection::ScopeRejected);
}

#[test]
fn missing_id_is_not_found() {
    let workspace = workspace();

    let got = check_scope(workspace.dir(), "no-such").expect_err("test expects not found");

    assert_eq!(got, Rejection::NotFound);
}
