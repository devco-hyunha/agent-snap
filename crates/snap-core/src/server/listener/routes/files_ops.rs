//! 파일 쓰기·CRUD Axum 라우트 핸들러. 도메인 로직은 `server::files::write_ops` 위임.

use axum::extract::Query;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::files::ops_types::FileCreateRequest;
use crate::server::files::ops_types::FileOpError;
use crate::server::files::ops_types::FilePathQuery;
use crate::server::files::ops_types::FileRenameRequest;
use crate::server::files::ops_types::FileWriteRequest;
use crate::server::files::ops_types::FileWriteResponse;
use crate::server::files::write_ops::create_project_entry;
use crate::server::files::write_ops::delete_project_entry;
use crate::server::files::write_ops::rename_project_entry;
use crate::server::files::write_ops::write_project_file;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

fn op_status(err: FileOpError) -> u16 {
    match err {
        FileOpError::Forbidden => 403,
        FileOpError::NotFound => 404,
        FileOpError::Conflict => 409,
        FileOpError::IoFailed => 500,
    }
}

/// 파일 저장(`POST /files/write`).
pub(super) async fn write_file_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<FileWriteRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match write_project_file(&s.project, &req.path, &req.content, req.expected_mtime_ms) {
        Ok(mtime_ms) => json_response(
            200,
            Some(FileWriteResponse {
                path: req.path,
                mtime_ms,
            }),
        ),
        Err(err) => json_response::<()>(op_status(err), None),
    }
}

/// 파일·폴더 생성(`POST /files/create`).
pub(super) async fn create_file_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<FileCreateRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match create_project_entry(&s.project, &req.path, req.is_dir) {
        Ok(()) => json_response(
            200,
            Some(serde_json::json!({ "created": true, "path": req.path })),
        ),
        Err(err) => json_response::<()>(op_status(err), None),
    }
}

/// 파일·폴더 이름 변경(`POST /files/rename`).
pub(super) async fn rename_file_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<FileRenameRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match rename_project_entry(&s.project, &req.from, &req.to) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "renamed": true }))),
        Err(err) => json_response::<()>(op_status(err), None),
    }
}

/// 파일·폴더 삭제(`DELETE /files?path=...`).
pub(super) async fn delete_file_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    Query(q): Query<FilePathQuery>,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    match delete_project_entry(&s.project, &q.path) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "deleted": true }))),
        Err(err) => json_response::<()>(op_status(err), None),
    }
}
