//! 변경(Diff) 탭 Hunk 단위 되돌리기 핸들러(`POST /diff/revert-hunk`).
//! 패치 헤더가 단일 허용 경로와 일치하는지 사전 검증하고 `--include`로 적용 대상을 제한함.

use std::io::Write;
use std::process::Command;
use std::process::Stdio;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::files::guard::resolve_project_path;
use crate::server::listener::routes::diff_git_types::GitActionResponse;
use crate::server::listener::routes::diff_git_types::GitRevertHunkRequest;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 패치 헤더(`--- `/`+++ `)가 지정한 단일 상대 경로와 정확히 일치하는지 검증.
fn patch_matches_single_path(patch: &str, rel: &str) -> bool {
    let expected_old = format!("--- a/{rel}");
    let expected_new = format!("+++ b/{rel}");
    let mut old_count = 0usize;
    let mut new_count = 0usize;
    for line in patch.lines() {
        if let Some(rest) = line.strip_prefix("--- ") {
            if rest.trim() != expected_old.trim_start_matches("--- ") {
                return false;
            }
            old_count += 1;
        } else if let Some(rest) = line.strip_prefix("+++ ") {
            if rest.trim() != expected_new.trim_start_matches("+++ ") {
                return false;
            }
            new_count += 1;
        }
    }
    old_count == 1 && new_count == 1
}

/// unified diff 패치를 역적용해 단일 Hunk만 되돌림.
pub(super) async fn revert_hunk_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(rej) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rej), None);
    }
    let Ok(req) = serde_json::from_str::<GitRevertHunkRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let rel = req.path.trim().replace('\\', "/");
    if resolve_project_path(&state.project, &rel).is_none()
        || !patch_matches_single_path(&req.patch, &rel)
    {
        return json_response::<()>(403, None);
    }
    let include_arg = format!("--include={rel}");
    let Ok(mut child) = Command::new("git")
        .args([
            "apply",
            "--reverse",
            "--whitespace=nowarn",
            &include_arg,
            "-",
        ])
        .current_dir(&state.project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    else {
        return json_response::<()>(500, None);
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(req.patch.as_bytes());
    }
    let Ok(out) = child.wait_with_output() else {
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
