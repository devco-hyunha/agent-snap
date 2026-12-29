//! 설정 조회·저장 라우트.

use std::path::Path;

use crate::server::session::body::parse_settings_body;
use crate::server::session::body_types::SettingsResponseBody;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::routes::allowed;
use crate::server::session::routes::rejected;
use crate::server::session::settings_jsonc::read_language_file;
use crate::server::session::settings_jsonc::read_queue_depth_file;
use crate::server::session::settings_jsonc::save_settings_jsonc;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;

/// 설정 조회 라우트. 토큰 인증 뒤 설정 파일에서 큐 깊이·언어를 읽음.
#[must_use]
pub fn read_settings_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
    fallback_depth: usize,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let config_path = project_dir.join("snap.jsonc");
    let queue_depth = read_queue_depth_file(&config_path).unwrap_or(fallback_depth);
    let language = read_language_file(&config_path);
    allowed(RouteBody::Settings(SettingsResponseBody {
        queue_depth,
        language,
    }))
}

/// 설정 쓰기 라우트. 토큰 인증 뒤 큐 깊이·언어를 JSONC 주석 보존으로 원자 저장.
#[must_use]
pub fn write_settings_route(
    context: &RouterContext,
    header_value: Option<&str>,
    body_text: &str,
    project_dir: &Path,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let Ok(body) = parse_settings_body(body_text) else {
        return rejected(Rejection::BodyRejected);
    };
    if let Some(lang) = &body.language
        && !matches!(lang.as_str(), "ko" | "en")
    {
        return rejected(Rejection::BodyRejected);
    }
    let config_path = project_dir.join("snap.jsonc");
    if save_settings_jsonc(&config_path, body.queue_depth, body.language.as_deref()).is_err() {
        return rejected(Rejection::TurnStoreFailed);
    }
    allowed(RouteBody::Settings(SettingsResponseBody {
        queue_depth: body.queue_depth,
        language: body.language,
    }))
}
