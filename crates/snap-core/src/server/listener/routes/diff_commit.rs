//! 변경(Diff) 탭 로컬 커밋 핸들러(`POST /diff/commit`). `push`·`--force`·`--amend` 미지원.

use std::process::Command;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::diff_git_types::GitActionResponse;
use crate::server::listener::routes::diff_git_types::GitCommitRequest;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 로컬 커밋 실행(`POST /diff/commit`).
pub(super) async fn commit_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(rej) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rej), None);
    }
    let Ok(req) = serde_json::from_str::<GitCommitRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let msg = req.message.trim();
    if msg.is_empty() {
        return json_response::<()>(400, None);
    }
    let Ok(out) = Command::new("git")
        .args(["commit", "-m", msg])
        .current_dir(&state.project)
        .output()
    else {
        return json_response::<()>(500, None);
    };
    if out.status.success() {
        json_response(
            200,
            Some(GitActionResponse {
                ok: true,
                detail: None,
            }),
        )
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        json_response(
            409,
            Some(GitActionResponse {
                ok: false,
                detail: Some(err),
            }),
        )
    }
}
