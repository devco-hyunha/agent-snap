//! 세션 이어 가기 라우트 왕복·거부·범위 격리 시험.

use snap_core::config::SecretString;
use snap_core::server::session::RouteBody;
use snap_core::server::session::RouterContext;
use snap_core::server::session::continue_route;
use snap_core::server::session::rejection::Rejection;
use snap_core::session::append_turn;

use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "test-route-token";

#[test]
fn continue_route_returns_stored_turns() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };
    let body = format!(r#"{{ "project": "{}" }}"#, project_path(workspace.dir()));

    let outcome = continue_route(
        &context,
        Some("Bearer test-route-token"),
        "sess-1",
        workspace.dir(),
        &body,
    );

    assert_eq!(outcome.status, 200);
    let Some(RouteBody::Continued(result)) = outcome.body else {
        panic!("expected continued body");
    };
    assert_eq!(result.session_id, "sess-1");
    assert_eq!(result.turns.len(), 1);
    assert_eq!(result.turns[0].input, "질문");
    assert_eq!(result.turns[0].output, "답변");
    assert!(result.skipped_reasons.is_empty());
}

#[test]
fn continue_route_of_missing_session_is_not_found() {
    let workspace = workspace();
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };
    let body = format!(r#"{{ "project": "{}" }}"#, project_path(workspace.dir()));

    let outcome = continue_route(
        &context,
        Some("Bearer test-route-token"),
        "no-such",
        workspace.dir(),
        &body,
    );

    // 이어 가기도 지목과 같은 접근 범위 규칙: 목록에 없는 ID는 거부.
    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(Rejection::NotFound));
    assert!(outcome.body.is_none());
}

/// 이어 가기 라우트는 본문 `project`가 다른 폴더여도 서버 기준 폴더만 봄.
#[test]
fn continue_route_ignores_body_project() {
    let server_ws = workspace();
    let other_ws = workspace();
    append_turn(other_ws.dir(), "sess-secret", &turn(1, "비밀", "답변")).expect("append succeeds");
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };
    let body = format!(r#"{{ "project": "{}" }}"#, project_path(other_ws.dir()));

    let outcome = continue_route(
        &context,
        Some("Bearer test-route-token"),
        "sess-secret",
        server_ws.dir(),
        &body,
    );

    assert_eq!(outcome.status, 404);
    assert_eq!(outcome.rejection, Some(Rejection::NotFound));
}

/// 프로젝트 경로를 json 문자열 값으로 씀(역슬래시 escapes 필요).
fn project_path(dir: &std::path::Path) -> String {
    dir.display().to_string().replace('\\', "\\\\")
}
