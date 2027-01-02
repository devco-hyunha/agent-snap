//! 우측 패널(파일·diff·코멘트) 라우트 핸들러.

use axum::extract::Query;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::diff::routes::comments_post_route;
use crate::server::diff::routes::comments_route;
use crate::server::diff::routes::diff_route;
use crate::server::diff::types::SessionQuery;
use crate::server::files::routes::files_route;
use crate::server::files::types::FilesQuery;
use crate::server::listener::reply::status_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::RouterContext;

/// 파일 조회 핸들러. 경로 가드 통과 후 항목 목록 또는 파일 내용 반환.
pub(super) async fn files_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FilesQuery>,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let project = state.workspace.current();
    let outcome = files_route(&ctx, header_of(&headers), &project, &query);
    json_response(outcome.status, outcome.body)
}

/// diff 조회 핸들러. 워킹 트리 변경을 파일별 diff로 반환.
pub(super) async fn diff_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let project = state.workspace.current();
    let outcome = diff_route(&ctx, header_of(&headers), &project);
    json_response(outcome.status, outcome.body)
}

/// 코멘트 조회 핸들러. 세션별 인라인 코멘트 반환.
pub(super) async fn comments_list_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SessionQuery>,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = comments_route(
        &ctx,
        header_of(&headers),
        &state.comments,
        &query.session_id,
    );
    json_response(outcome.status, outcome.body)
}

/// 코멘트 등록 핸들러. 보관소 적재와 세션 큐 주입.
pub(super) async fn comments_post_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let status = comments_post_route(
        &ctx,
        header_of(&headers),
        &state.comments,
        &state.queues,
        state.config.agent.queue_depth,
        &body,
    );
    status_response(status, serde_json::json!({ "stored": status == 200 }))
}
