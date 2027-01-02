//! 커스텀 슬래시 명령 조회 핸들러. 프로젝트 `.snap/commands` → 사용자 `config_dir/commands` 순으로 수집.

use std::collections::BTreeMap;
use std::path::Path;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::consts::server::COMMANDS_DIR_NAME;
use crate::consts::server::COMMANDS_MAX_COUNT;
use crate::consts::server::COMMANDS_MAX_FILE_BYTES;
use crate::consts::session::SNAP_DIR_NAME;
use crate::server::listener::routes::commands_types::CommandsListResponse;
use crate::server::listener::routes::commands_types::CustomCommandEntry;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 커스텀 슬래시 명령 목록 조회 핸들러.
pub(super) async fn list_commands_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let commands = collect_custom_commands(&state.project, &state.config_dir);
    json_response(200, Some(CommandsListResponse { commands }))
}

/// 프로젝트·사용자 명령 폴더를 우선순위로 읽어 중복 제거된 목록 반환.
pub fn collect_custom_commands(project_dir: &Path, config_dir: &Path) -> Vec<CustomCommandEntry> {
    let mut map: BTreeMap<String, CustomCommandEntry> = BTreeMap::new();
    let user_dir = config_dir.join(COMMANDS_DIR_NAME);
    load_dir_into(&user_dir, "user", &mut map);
    let project_cmd_dir = project_dir.join(SNAP_DIR_NAME).join(COMMANDS_DIR_NAME);
    load_dir_into(&project_cmd_dir, "project", &mut map);
    map.into_values().take(COMMANDS_MAX_COUNT).collect()
}

/// 지정 폴더의 `.md` 파일을 읽어 명령 맵에 삽입(동일 이름은 나중 호출이 덮어씀).
fn load_dir_into(dir: &Path, source: &'static str, map: &mut BTreeMap<String, CustomCommandEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let key = stem.trim().to_ascii_lowercase();
        if key.is_empty()
            || !key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            continue;
        }
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.len() as usize > COMMANDS_MAX_FILE_BYTES {
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let content = raw.trim().to_owned();
        if content.is_empty() {
            continue;
        }
        let description = first_summary_line(&content);
        map.insert(
            key.clone(),
            CustomCommandEntry {
                command: format!("/{key}"),
                description,
                content,
                source,
            },
        );
    }
}

/// 마크다운 본문에서 첫 비어 있지 않은 요약 한 줄 추출.
fn first_summary_line(content: &str) -> String {
    content
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| {
            line.trim_start_matches('#')
                .trim()
                .chars()
                .take(80)
                .collect()
        })
        .unwrap_or_default()
}
