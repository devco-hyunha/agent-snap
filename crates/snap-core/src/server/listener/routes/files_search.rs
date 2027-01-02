//! 워크스페이스 전역 텍스트 검색 핸들러(`GET /files/search`).

use axum::extract::Query;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::files::ops_types::FileSearchQuery;
use crate::server::files::search::search_project_files;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 전역 텍스트 검색 핸들러(`GET /files/search?q=...`).
pub(super) async fn search_files_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    Query(q): Query<FileSearchQuery>,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    json_response(
        200,
        Some(search_project_files(&s.project, &q.q, q.case_sensitive)),
    )
}
