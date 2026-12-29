//! 워크스페이스 조회·전환 핸들러. 허용 목록 검증과 활성 턴 중 전환 차단을 강제함.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::listener::routes::turn_guard::has_active_turns;
use crate::server::listener::routes::workspace_types::WorkspaceItem;
use crate::server::listener::routes::workspace_types::WorkspaceResponse;
use crate::server::listener::routes::workspace_types::WorkspaceSwitchRequest;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 현재 선택된 워크스페이스(허용 목록 내 경로만 저장, `set_current_dir` 금지).
static SELECTED_WORKSPACE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

fn selected_workspace() -> &'static Mutex<Option<PathBuf>> {
    SELECTED_WORKSPACE.get_or_init(|| Mutex::new(None))
}

fn item_of(path: &Path) -> WorkspaceItem {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let raw_root = resolved.display().to_string();
    let root = raw_root
        .strip_prefix(r"\\?\")
        .map_or(raw_root.clone(), str::to_owned);
    let name = resolved
        .file_name()
        .and_then(|n| n.to_str())
        .map_or_else(|| root.clone(), str::to_owned);
    WorkspaceItem { name, root }
}

/// 워크스페이스 조회 핸들러. 바인딩된 기본 경로와 선택 경로를 반환.
pub(super) async fn workspace_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let current_path = selected_workspace()
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_else(|| state.project.clone());
    let current = item_of(&current_path);
    let allowed = vec![item_of(&state.project)];
    json_response(200, Some(WorkspaceResponse { current, allowed }))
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
    let item = item_of(&state.project);
    if req.root.trim() != item.root {
        return json_response::<()>(403, None);
    }
    if let Ok(mut guard) = selected_workspace().lock() {
        *guard = Some(state.project.clone());
    }
    json_response(
        200,
        Some(WorkspaceResponse {
            current: item.clone(),
            allowed: vec![item],
        }),
    )
}
