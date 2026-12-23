//! 새 세션 생성 라우트 시험. 세션 파일이 만들어지고 ID가 돌아옴.

use snap_core::config::SecretString;
use snap_core::server::session::RouteBody;
use snap_core::server::session::RouterContext;
use snap_core::server::session::create_session_route;
use snap_core::server::session::rejection::Rejection;

use crate::workspace::workspace;

const TOKEN: &str = "create-route-token";

fn context() -> RouterContext {
    RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    }
}

#[test]
fn create_route_returns_new_session_id() {
    let workspace = workspace();
    let outcome = create_session_route(
        &context(),
        Some("Bearer create-route-token"),
        workspace.dir(),
    );

    assert_eq!(outcome.status, 200);
    let Some(RouteBody::Created(body)) = outcome.body else {
        panic!("expected created body");
    };
    assert!(!body.session_id.is_empty());
    // 실제 세션 파일이 만들어졌는지 확인.
    let session_file = workspace
        .dir()
        .join(".snap")
        .join("sessions")
        .join(format!("{}.jsonl", body.session_id));
    assert!(session_file.exists(), "session file was created");
}

#[test]
fn create_route_without_header_is_auth_rejected() {
    let workspace = workspace();
    let outcome = create_session_route(&context(), None, workspace.dir());

    assert_eq!(outcome.status, 401);
    assert_eq!(outcome.rejection, Some(Rejection::AuthRejected));
}
