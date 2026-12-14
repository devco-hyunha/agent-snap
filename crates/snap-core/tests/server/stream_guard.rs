//! 스트리밍 라우트 가드 시험. 토큰 인증·접근 범위는 세션 라우트 가드(`session::guard`)를 직접 부른다.

use snap_core::config::SecretString;
use snap_core::server::session::guard::check_scope;
use snap_core::server::session::guard::check_token;
use snap_core::server::session::rejection::Rejection;
use snap_core::server::stream::types::StreamContext;
use snap_core::session::append_turn;

use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "stream-guard-token";

fn context() -> StreamContext {
    StreamContext {
        token: SecretString::new(TOKEN.to_owned()),
    }
}

#[test]
fn matching_header_passes_token_check() {
    let got = check_token(Some("Bearer stream-guard-token"), &context().token);

    assert!(got.is_ok(), "matching token passes");
}

#[test]
fn wrong_header_is_auth_rejected() {
    let got = check_token(Some("Bearer wrong"), &context().token).expect_err("rejects");

    assert_eq!(got, Rejection::AuthRejected);
}

#[test]
fn missing_header_is_auth_rejected() {
    let got = check_token(None, &context().token).expect_err("rejects");

    assert_eq!(got, Rejection::AuthRejected);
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

    let got = check_scope(workspace.dir(), "../other").expect_err("rejects");

    assert_eq!(got, Rejection::ScopeRejected);
}

#[test]
fn missing_id_is_not_found() {
    let workspace = workspace();

    let got = check_scope(workspace.dir(), "no-such").expect_err("rejects");

    assert_eq!(got, Rejection::NotFound);
}
