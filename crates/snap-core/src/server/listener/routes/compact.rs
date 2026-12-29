//! 세션 수동 컨텍스트 압축 라우트(`POST /sessions/{id}/compact`) 및 전송 맥락 오버라이드 캐시.
//! 원본 세션 `.jsonl`은 보존하고(결정 71) 다음 턴 전송 맥락에만 압축 결과를 적용.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::OnceLock;

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::agent::chat::compact::AttemptState;
use crate::agent::chat::compact::ConstraintRegistry;
use crate::agent::chat::compact_session_turns;
use crate::agent::chat::config_window;
use crate::server::listener::reply::status_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::session::resume_session;

type CompactedTurns = Vec<(String, String)>;
static COMPACT_CACHE: OnceLock<Mutex<HashMap<String, CompactedTurns>>> = OnceLock::new();

fn compact_cache() -> &'static Mutex<HashMap<String, CompactedTurns>> {
    COMPACT_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 수동 압축된 다음 턴 전송 맥락을 소비해 반환. 없으면 없음.
#[must_use]
pub(crate) fn take_compacted_turns(session_id: &str) -> Option<CompactedTurns> {
    compact_cache()
        .lock()
        .ok()
        .and_then(|mut map| map.remove(session_id))
}

/// 세션 이력에 대해 정본 2단 압축 파이프라인을 실행하고 다음 턴 전송 맥락에 반영.
pub(super) async fn compact_session_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    if check_token(header_of(&headers), state.token.token()).is_err() {
        return status_response(401, serde_json::json!({ "error": "unauthorized" }));
    }
    if check_scope(&state.project, &session_id).is_err() {
        return status_response(404, serde_json::json!({ "error": "not_found" }));
    }
    let Ok(resumed) = resume_session(&state.project, &session_id) else {
        return status_response(404, serde_json::json!({ "error": "not_found" }));
    };
    let prior_turns: CompactedTurns = resumed
        .turns
        .into_iter()
        .map(|t| (t.input, t.output))
        .collect();
    let before = prior_turns.len();
    let window = config_window(&state.config);
    let mut attempt_state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let (after_turns, notices) = compact_session_turns(
        prior_turns,
        window / 2,
        window,
        &mut attempt_state,
        &mut registry,
        None,
    );
    let after_len = after_turns.len();
    if let Ok(mut map) = compact_cache().lock() {
        map.insert(session_id, after_turns);
    }
    status_response(
        200,
        serde_json::json!({
            "compacted": true,
            "before_turns": before,
            "after_turns": after_len,
            "notices": notices,
        }),
    )
}
