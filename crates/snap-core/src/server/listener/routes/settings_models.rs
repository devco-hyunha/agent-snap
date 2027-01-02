//! 설정 모델 CRUD 핸들러(`POST/PUT/DELETE /settings/models`).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::config::save::ModelChanges;
use crate::config::save::add_model;
use crate::config::save::remove_model;
use crate::config::save::update_model;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::settings_config_types::ModelDeleteRequest;
use crate::server::listener::routes::settings_config_types::ModelUpsertRequest;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 모델 추가(`POST /settings/models`).
pub(super) async fn add_model_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<ModelUpsertRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match add_model(
        &s.config_dir,
        &req.endpoint,
        &req.name,
        &req.id,
        req.context_window,
    ) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "ok": true }))),
        Err(_) => json_response::<()>(400, None),
    }
}

/// 모델 수정(`PUT /settings/models`).
pub(super) async fn update_model_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<ModelUpsertRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let changes = ModelChanges {
        id: Some(req.id),
        context_window: req.context_window,
        reasoning: None,
        tool_call_form: None,
    };
    match update_model(&s.config_dir, &req.endpoint, &req.name, &changes) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "ok": true }))),
        Err(_) => json_response::<()>(400, None),
    }
}

/// 모델 삭제(`DELETE /settings/models`).
pub(super) async fn delete_model_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<ModelDeleteRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    match remove_model(&s.config_dir, &req.endpoint, &req.name) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "ok": true }))),
        Err(_) => json_response::<()>(400, None),
    }
}
