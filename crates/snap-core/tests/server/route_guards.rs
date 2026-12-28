//! 세션 라우트 요청별 인증 거침 시험. 라우트가 매 요청에서 토큰을 확인함.

use snap_core::config::SecretString;
use snap_core::server::session::RouterContext;
use snap_core::server::session::continue_route;
use snap_core::server::session::rejection::Rejection;
use snap_core::server::session::session_route;
use snap_core::session::append_turn;

use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "route-guard-token";

#[test]
fn session_route_rejects_without_header() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };

    let outcome = session_route(&context, None, "sess-1", workspace.dir());

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(Rejection::AuthRejected));
    assert!(outcome.body.is_none(), "rejected route has no body");
}

#[test]
fn session_route_rejects_wrong_token() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };

    let outcome = session_route(&context, Some("Bearer wrong"), "sess-1", workspace.dir());

    assert_eq!(outcome.status, 401);
}

#[test]
fn continue_route_rejects_before_body_parse() {
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };

    let workspace = workspace();
    let outcome = continue_route(&context, None, "sess-1", workspace.dir(), "not-json");

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(Rejection::AuthRejected));
}

#[test]
fn continue_route_with_bad_body_is_body_rejected() {
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };

    let workspace = workspace();
    let outcome = continue_route(
        &context,
        Some("Bearer route-guard-token"),
        "sess-1",
        workspace.dir(),
        "not-json",
    );

    assert_eq!(outcome.status, 400);
    assert_eq!(outcome.rejection, Some(Rejection::BodyRejected));
}

#[test]
fn session_route_with_other_project_is_not_found() {
    let other = workspace();
    append_turn(other.dir(), "sess-x", &turn(1, "질문", "답변")).expect("append succeeds");
    let current = workspace();
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };

    // 세션 있는 다른 프로젝트의 ID를 현재 폴더에서 지목하면 목록에 없어 거부.
    let outcome = session_route(
        &context,
        Some("Bearer route-guard-token"),
        "sess-x",
        current.dir(),
    );

    assert_eq!(
        outcome.status, 404,
        "another project's session is not addressable here"
    );
}
