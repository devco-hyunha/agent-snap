//! 세션 조회·목록·생성·이어가기·이름 변경·아카이브 라우트 핸들러.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::RouterContext;
use crate::server::session::archive_session_route;
use crate::server::session::continue_route;
use crate::server::session::create_session_route;
use crate::server::session::list_sessions_route;
use crate::server::session::rename_session_route;
use crate::server::session::session_route;

/// 지목 라우트 핸들러. 세션 ID와 토큰 헤더를 정본 함수에 전달.
pub(super) async fn session_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = session_route(&ctx, header_of(&headers), &session_id, &state.project);
    json_response(outcome.status, outcome.body)
}

/// 이어 가기 라우트 핸들러. 본문을 정본 함수에 전달.
pub(super) async fn continue_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = continue_route(
        &ctx,
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    json_response(outcome.status, outcome.body)
}

/// 세션 목록 조회 핸들러. 토큰 확인 뒤 프로젝트 세션 목록 반환.
pub(super) async fn list_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = list_sessions_route(&ctx, header_of(&headers), &state.project);
    json_response(outcome.status, outcome.body)
}

/// 새 세션 생성 핸들러. 토큰 확인 뒤 세션 파일 생성.
pub(super) async fn create_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = create_session_route(&ctx, header_of(&headers), &state.project);
    json_response(outcome.status, outcome.body)
}

/// 세션 이름 변경 핸들러. 메타데이터 파일에 이름 기록.
pub(super) async fn rename_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = rename_session_route(
        &ctx,
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    json_response(outcome.status, outcome.body)
}

/// 세션 아카이브 핸들러. 세션 파일을 아카이브 폴더로 이동.
pub(super) async fn archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let outcome = archive_session_route(&ctx, header_of(&headers), &session_id, &state.project);
    json_response(outcome.status, outcome.body)
}
