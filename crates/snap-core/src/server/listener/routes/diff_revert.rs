//! 변경사항 파일 단위 되돌리기 핸들러(`POST /diff/revert`).
//! 경로 순회(`..`·절대 경로·`.` 단독)를 차단하고 작업 폴더 안 단일 파일만 `git checkout -- <path>`로 복원.

use std::path::Component;
use std::path::Path;
use std::process::Command;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::diff_revert_types::RevertRequest;
use crate::server::listener::routes::diff_revert_types::RevertResponse;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

fn is_safe_single_file_path(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let path = Path::new(trimmed);
    if path.is_absolute() {
        return false;
    }
    let mut normal_count = 0usize;
    for comp in path.components() {
        match comp {
            Component::Normal(_) => normal_count += 1,
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    normal_count > 0
}

/// 변경된 단일 파일을 HEAD 상태로 되돌림.
pub(super) async fn revert_diff_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let Ok(req) = serde_json::from_str::<RevertRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let rel = req.path.trim().to_owned();
    if !is_safe_single_file_path(&rel) || state.project.join(&rel).is_dir() {
        return json_response::<()>(403, None);
    }
    let ok = Command::new("git")
        .arg("checkout")
        .arg("--")
        .arg(&rel)
        .current_dir(&state.project)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        return json_response::<()>(500, None);
    }
    json_response(
        200,
        Some(RevertResponse {
            reverted: true,
            path: rel,
        }),
    )
}
