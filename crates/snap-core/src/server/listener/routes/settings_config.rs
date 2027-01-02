//! 설정 엔드포인트·모델 조회 핸들러(`GET /settings/config`). API 키는 마스킹만 반환.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::config::find_api_key;
use crate::config::read_config;
use crate::config::read_credentials;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::settings_config_types::SettingsConfigResponse;
use crate::server::listener::routes::settings_config_types::SettingsEndpointSummary;
use crate::server::listener::routes::settings_config_types::SettingsModelSummary;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

fn mask_secret(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    if chars.len() <= 4 {
        return "****".to_owned();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("****{tail}")
}

/// 엔드포인트·모델·키 등록 여부 조회(`GET /settings/config`).
pub(super) async fn read_config_handler(State(s): State<AppState>, h: HeaderMap) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let cfg = read_config(&s.config_dir).unwrap_or_else(|_| (*s.config).clone());
    let keys = read_credentials(&s.config_dir).ok();
    let endpoints = cfg
        .endpoints
        .iter()
        .map(|ep| {
            let masked = keys
                .as_ref()
                .and_then(|table| find_api_key(table, &ep.name))
                .map(|secret| mask_secret(secret.expose()));
            SettingsEndpointSummary {
                name: ep.name.clone(),
                kind: ep.kind.clone(),
                base_url: ep.base_url.expose().to_owned(),
                has_key: masked.is_some(),
                key_masked: masked,
                models: ep
                    .models
                    .iter()
                    .map(|m| SettingsModelSummary {
                        name: m.name.clone(),
                        id: m.id.clone(),
                        context_window: m.context_window,
                    })
                    .collect(),
            }
        })
        .collect();
    json_response(200, Some(SettingsConfigResponse { endpoints }))
}
