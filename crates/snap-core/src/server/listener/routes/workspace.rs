//! 워크스페이스 조회·등록·전환 핸들러. 허용 목록 검증과 활성 턴 중 전환 차단을 강제함.

use std::path::Path;
use std::path::PathBuf;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::listener::routes::turn_guard::has_active_turns;
use crate::server::listener::routes::workspace_path::normalize_dir;
use crate::server::listener::routes::workspace_types::WorkspaceItem;
use crate::server::listener::routes::workspace_types::WorkspaceRegisterRequest;
use crate::server::listener::routes::workspace_types::WorkspaceResponse;
use crate::server::listener::routes::workspace_types::WorkspaceSwitchRequest;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

fn item_of(path: &Path) -> WorkspaceItem {
    let resolved = normalize_dir(path);
    let root = resolved.display().to_string();
    let name = resolved
        .file_name()
        .and_then(|n| n.to_str())
        .map_or_else(|| root.clone(), str::to_owned);
    WorkspaceItem { name, root }
}

fn response_of(state: &AppState) -> WorkspaceResponse {
    let current = item_of(&state.workspace.current());
    let allowed = state
        .workspace
        .allowed()
        .into_iter()
        .map(|p| item_of(&p))
        .collect();
    WorkspaceResponse { current, allowed }
}

/// 워크스페이스 조회 핸들러. 현재 활성 경로와 동적 허용 목록을 반환.
pub(super) async fn workspace_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    json_response(200, Some(response_of(&state)))
}

/// 워크스페이스 등록 핸들러. 존재하는 폴더를 정규화해 허용 목록에 추가.
pub(super) async fn register_workspace_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let Ok(req) = serde_json::from_str::<WorkspaceRegisterRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let trimmed = req.root.trim();
    if trimmed.is_empty() {
        return json_response::<()>(400, None);
    }
    let candidate = PathBuf::from(trimmed);
    if state.workspace.register(&candidate).is_none() {
        return json_response::<()>(400, None);
    }
    json_response(200, Some(response_of(&state)))
}

/// 워크스페이스 전환 핸들러. 활성 턴이 있으면 409, 허용 목록 밖 경로는 403으로 차단.
pub(super) async fn switch_workspace_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    if has_active_turns() {
        return json_response::<()>(409, None);
    }
    let Ok(req) = serde_json::from_str::<WorkspaceSwitchRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let candidate = PathBuf::from(req.root.trim());
    if state.workspace.switch(&candidate).is_none() {
        return json_response::<()>(403, None);
    }
    json_response(200, Some(response_of(&state)))
}
