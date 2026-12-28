//! 세션 라우트 지목 왕복 시험. 저장한 세션 ID가 라우트를 통해 되돌아옴.

use snap_core::config::SecretString;
use snap_core::server::session::RouteBody;
use snap_core::server::session::RouterContext;
use snap_core::server::session::body_types::AddressResponseBody;
use snap_core::server::session::session_route;
use snap_core::session::append_turn;

use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "test-route-token";

#[test]
fn session_route_returns_addressed_id() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };

    let outcome = session_route(
        &context,
        Some("Bearer test-route-token"),
        "sess-1",
        workspace.dir(),
    );

    assert_eq!(outcome.status, 200);
    assert_eq!(
        outcome.body,
        Some(RouteBody::Addressed(AddressResponseBody {
            session_id: "sess-1".to_owned(),
        }))
    );
}
