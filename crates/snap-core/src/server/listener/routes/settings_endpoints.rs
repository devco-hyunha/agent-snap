//! 설정 엔드포인트 CRUD 핸들러(`POST/PUT/DELETE /settings/endpoints`).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::config::save::add_endpoint;
use crate::config::save::remove_endpoint;
use crate::config::save::update_endpoint;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::settings_config_types::EndpointDeleteRequest;
use crate::server::listener::routes::settings_config_types::EndpointUpsertRequest;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 엔드포인트 추가(`POST /settings/endpoints`).
pub(super) async fn add_endpoint_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<EndpointUpsertRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match add_endpoint(&s.config_dir, &req.name, &req.base_url, &req.kind) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "ok": true }))),
        Err(_) => json_response::<()>(400, None),
    }
}

/// 엔드포인트 수정(`PUT /settings/endpoints`).
pub(super) async fn update_endpoint_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<EndpointUpsertRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match update_endpoint(&s.config_dir, &req.name, &req.base_url, &req.kind) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "ok": true }))),
        Err(_) => json_response::<()>(400, None),
    }
}

/// 엔드포인트 삭제(`DELETE /settings/endpoints`).
pub(super) async fn delete_endpoint_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<EndpointDeleteRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match remove_endpoint(&s.config_dir, &req.name) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "ok": true }))),
        Err(_) => json_response::<()>(400, None),
    }
}
