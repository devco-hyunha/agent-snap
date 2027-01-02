//! 프로젝트 규칙 파일 조회·저장 핸들러(`GET/POST /settings/rules`).

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::consts::agent::PROJECT_RULES_FILE_NAME;
use crate::consts::session::SNAP_DIR_NAME;
use crate::jsonc::write_text_atomic;
use crate::server::files::guard::resolve_project_path;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::settings_config_types::RuleFileEntry;
use crate::server::listener::routes::settings_config_types::RuleSaveRequest;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 프로젝트 규칙 파일 목록 조회(`GET /settings/rules`).
pub(super) async fn list_rules_handler(State(s): State<AppState>, h: HeaderMap) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let mut rules = Vec::new();
    let content =
        std::fs::read_to_string(s.project.join(PROJECT_RULES_FILE_NAME)).unwrap_or_default();
    rules.push(RuleFileEntry {
        path: PROJECT_RULES_FILE_NAME.to_owned(),
        content,
    });
    let dir = s.project.join(SNAP_DIR_NAME).join("rules");
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && p.extension().and_then(|e| e.to_str()) == Some("md")
                && let Ok(rel) = p.strip_prefix(&s.project)
                && let Ok(text) = std::fs::read_to_string(&p)
            {
                rules.push(RuleFileEntry {
                    path: rel.to_string_lossy().replace('\\', "/"),
                    content: text,
                });
            }
        }
    }
    json_response(200, Some(serde_json::json!({ "rules": rules })))
}

/// 프로젝트 규칙 파일 저장(`POST /settings/rules`, `resolve_project_path` 경계 검증).
pub(super) async fn save_rule_handler(
    State(s): State<AppState>,
    h: HeaderMap,
    body: String,
) -> Response {
    if let Err(r) = check_token(header_of(&h), s.token.token()) {
        return json_response::<()>(status_of(r), None);
    }
    let Ok(req) = serde_json::from_str::<RuleSaveRequest>(&body) else {
        return json_response::<()>(400, None);
    };
    let rel = req.path.trim().replace('\\', "/");
    let allowed =
        rel == PROJECT_RULES_FILE_NAME || (rel.starts_with(".snap/rules/") && rel.ends_with(".md"));
    if !allowed {
        return json_response::<()>(403, None);
    }
    let Some(target) = resolve_project_path(&s.project, &rel) else {
        return json_response::<()>(403, None);
    };
    if let Some(parent) = target.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match write_text_atomic(&target, &req.content) {
        Ok(()) => json_response(200, Some(serde_json::json!({ "saved": true, "path": rel }))),
        Err(_) => json_response::<()>(500, None),
    }
}
