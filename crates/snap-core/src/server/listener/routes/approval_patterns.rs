//! 영속 승인 패턴 조회·삭제 핸들러(`GET /approval/patterns`, `DELETE /approval/patterns/{index}`).

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::approval::pattern_store::delete_persisted_pattern;
use crate::server::approval::pattern_store::load_persisted_patterns;
use crate::server::approval::session_allow::replace_pattern_allows;
use crate::server::listener::routes::approval_patterns_types::ApprovalPatternsResponse;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 영속 승인 패턴 목록 조회 핸들러.
pub(super) async fn list_patterns_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let patterns = load_persisted_patterns(&state.config_dir, &state.project);
    json_response(200, Some(ApprovalPatternsResponse { patterns }))
}

/// 지정 인덱스의 영속 승인 패턴 삭제 후 메모리 승인 보드 동기화.
pub(super) async fn delete_pattern_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(index): Path<usize>,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let Some(patterns) = delete_persisted_pattern(&state.config_dir, &state.project, index) else {
        return json_response::<()>(404, None);
    };
    replace_pattern_allows(patterns.clone());
    json_response(200, Some(ApprovalPatternsResponse { patterns }))
}
