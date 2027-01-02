//! API 키 원자 저장·삭제 핸들러(`PUT/DELETE /settings/keys/{endpoint}`).

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::config::save::add_key;
use crate::config::save::remove_key;
use crate::config::save::update_key;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::settings_config_types::KeyPutRequest;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// API 키 추가·갱신(`credentials.jsonc` 원자 기록).
pub(super) async fn put_key_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(endpoint): Path<String>,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<KeyPutRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    if req.key.trim().is_empty() {
        return json_response::<()>(400, None);
    }
    let res = update_key(&s.config_dir, &endpoint, &req.key)
        .or_else(|_| add_key(&s.config_dir, &endpoint, &req.key));
    match res {
        Ok(()) => json_response(200, Some(serde_json::json!({ "saved": true }))),
        Err(_) => json_response::<()>(400, None),
    }
}

/// API 키 삭제(`DELETE /settings/keys/{endpoint}`).
pub(super) async fn delete_key_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(endpoint): Path<String>,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    match remove_key(&s.config_dir, &endpoint) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "deleted": true }))),
        Err(_) => json_response::<()>(404, None),
    }
}
