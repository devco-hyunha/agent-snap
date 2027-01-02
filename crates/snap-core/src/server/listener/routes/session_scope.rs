//! 세션 지목 쿼리(`?project=<경로>`) 타입 및 토큰 인증 후 프로젝트 폴더 범위 검증.

use std::path::PathBuf;

use axum::http::HeaderMap;
use axum::response::Response;
use serde::Deserialize;

use crate::consts::server::SESSION_AUTH_STATUS;
use crate::consts::server::SESSION_SCOPE_STATUS;
use crate::server::listener::reply::status_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;

/// 다른 프로젝트 세션 조회용 쿼리 파라미터.
#[derive(Debug, Default, Deserialize)]
pub(super) struct ProjectQuery {
    /// 사용자가 지정한 프로젝트 폴더 경로(선택). 파일 경로는 거부.
    #[serde(default)]
    pub project: Option<String>,
}

/// 토큰 인증을 먼저 확인한 뒤 쿼리 `project` 폴더 범위를 검증해 반환.
pub(super) fn authorize_project_scope(
    state: &AppState,
    headers: &HeaderMap,
    query: &ProjectQuery,
) -> Result<PathBuf, Box<Response>> {
    if check_token(header_of(headers), state.token.token()).is_err() {
        return Err(Box::new(status_response(
            SESSION_AUTH_STATUS,
            serde_json::json!({ "error": "unauthorized" }),
        )));
    }
    let Some(raw) = query
        .project
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(state.workspace.current());
    };
    let candidate = PathBuf::from(raw);
    if !candidate.is_dir() {
        return Err(Box::new(status_response(
            SESSION_SCOPE_STATUS,
            serde_json::json!({ "error": "invalid_project_scope" }),
        )));
    }
    Ok(candidate)
}
