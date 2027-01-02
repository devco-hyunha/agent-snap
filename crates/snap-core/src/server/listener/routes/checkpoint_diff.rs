//! 체크포인트 턴별 Diff 미리보기 핸들러(`GET /sessions/{id}/checkpoints/{index}/diff`).

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::checkpoint_types::CheckpointDiffResponse;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;
use crate::session::resume_session;
use crate::tools::checkpoint::location::shadow_dir_for;
use crate::tools::checkpoint::shadow;

/// 지정한 1-based 체크포인트와 현재 작업 트리 간 unified diff 반환.
pub(super) async fn checkpoint_diff_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((session_id, index)): Path<(String, usize)>,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    if let Err(rejection) = check_scope(&state.project, &session_id) {
        return json_response::<()>(status_of(rejection), None);
    }
    if index == 0 {
        return json_response::<()>(404, None);
    }
    let store_dir = shadow_dir_for(&state.config_dir, &state.project);
    let commits = shadow::list_commits(&store_dir, 50);
    let total = resume_session(&state.project, &session_id)
        .map(|resumed| resumed.turns.len())
        .unwrap_or(0);
    if total == 0 || index > total {
        return json_response::<()>(404, None);
    }
    let rev = total.saturating_sub(index);
    let diff = commits
        .get(rev)
        .and_then(|(hash, _)| shadow::diff_commit(&store_dir, &state.project, hash))
        .unwrap_or_default();
    json_response(200, Some(CheckpointDiffResponse { index, diff }))
}
