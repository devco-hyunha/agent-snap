//! 변경(Diff) 탭 파일 스테이징·언스테이징 핸들러(`POST /diff/stage`, `POST /diff/unstage`).

use std::process::Command;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::files::guard::resolve_project_path;
use crate::server::listener::routes::diff_git_types::GitActionResponse;
use crate::server::listener::routes::diff_git_types::GitPathRequest;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 단일 파일 스테이징(`POST /diff/stage`).
pub(super) async fn stage_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    run_path_git(state, headers, body, &["add", "--"])
}

/// 단일 파일 언스테이징(`POST /diff/unstage`).
pub(super) async fn unstage_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    run_path_git(state, headers, body, &["reset", "HEAD", "--"])
}

fn run_path_git(state: AppState, headers: HeaderMap, body: String, args: &[&str]) -> Response {
    if let Err(rej) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rej), None);
    }
    let Ok(req) = serde_json::from_str::<GitPathRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let rel = req.path.trim();
    if resolve_project_path(&state.project, rel).is_none() {
        return json_response::<()>(403, None);
    }
    let ok = Command::new("git")
        .args(args)
        .arg(rel)
        .current_dir(&state.project)
        .status()
        .is_ok_and(|s| s.success());
    if ok {
        json_response(
            200,
            Some(GitActionResponse {
                ok: true,
                detail: None,
            }),
        )
    } else {
        json_response(
            500,
            Some(GitActionResponse {
                ok: false,
                detail: None,
            }),
        )
    }
}
