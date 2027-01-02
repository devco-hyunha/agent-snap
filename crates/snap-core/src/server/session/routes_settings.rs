//! 설정 조회·저장 라우트.

use std::path::Path;

use crate::config::snap_file_in;
use crate::server::session::body::parse_settings_body;
use crate::server::session::body_types::SettingsResponseBody;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::routes::allowed;
use crate::server::session::routes::rejected;
use crate::server::session::settings_jsonc::read_agent_bool_file;
use crate::server::session::settings_jsonc::read_language_file;
use crate::server::session::settings_jsonc::read_monitor_mode_file;
use crate::server::session::settings_jsonc::read_queue_depth_file;
use crate::server::session::settings_jsonc::save_settings_jsonc;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;

/// 설정 조회 라우트. 토큰 인증 뒤 사용자 설정 폴더의 `snap.jsonc`에서 큐 깊이·언어를 읽음.
#[must_use]
pub fn read_settings_route(
    context: &RouterContext,
    header_value: Option<&str>,
    config_dir: &Path,
    fallback_depth: usize,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let config_path = snap_file_in(config_dir);
    let queue_depth = read_queue_depth_file(&config_path).unwrap_or(fallback_depth);
    let language = read_language_file(&config_path);
    allowed(RouteBody::Settings(SettingsResponseBody {
        queue_depth,
        language,
        enable_symbol_tools: read_agent_bool_file(&config_path, "enable_symbol_tools"),
        enable_web_tools: read_agent_bool_file(&config_path, "enable_web_tools"),
        enable_execute_tool: read_agent_bool_file(&config_path, "enable_execute_tool"),
        monitor_mode: read_monitor_mode_file(&config_path),
        prevent_sleep: read_agent_bool_file(&config_path, "prevent_sleep"),
        sleep_prevent_supported: crate::server::sleep::is_sleep_prevent_supported(),
    }))
}

/// 설정 쓰기 라우트. 토큰 인증 뒤 사용자 설정 폴더의 `snap.jsonc`에 주석 보존 원자 저장.
#[must_use]
pub fn write_settings_route(
    context: &RouterContext,
    header_value: Option<&str>,
    body_text: &str,
    config_dir: &Path,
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
    if let Some(mode) = &body.monitor_mode
        && !matches!(mode.as_str(), "off" | "detect_only" | "correct")
    {
        return rejected(Rejection::BodyRejected);
    }
    let config_path = snap_file_in(config_dir);
    if save_settings_jsonc(&config_path, &body).is_err() {
        return rejected(Rejection::TurnStoreFailed);
    }
    allowed(RouteBody::Settings(SettingsResponseBody {
        queue_depth: body.queue_depth,
        language: body.language,
        enable_symbol_tools: body.enable_symbol_tools,
        enable_web_tools: body.enable_web_tools,
        enable_execute_tool: body.enable_execute_tool,
        monitor_mode: body.monitor_mode,
        prevent_sleep: body.prevent_sleep,
        sleep_prevent_supported: crate::server::sleep::is_sleep_prevent_supported(),
    }))
}
