//! 체크포인트 2플래그 3모드 복원 핸들러(결정 111).
//! `restore_code`는 그림자 Git 복원, `restore_conversation`은 마지막 저장 턴을 원자 제거함.

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::checkpoint_types::CheckpointEntrySummary;
use crate::server::listener::routes::checkpoint_types::CheckpointListResponse;
use crate::server::listener::routes::checkpoint_types::CheckpointRestoreRequest;
use crate::server::listener::routes::checkpoint_types::CheckpointRestoreResponse;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::session::pop_last_turn;
use crate::session::resume_session;
use crate::tools::checkpoint::location::shadow_dir_for;
use crate::tools::checkpoint::shadow;

/// 체크포인트 타임라인 목록 조회 핸들러.
pub(super) async fn list_checkpoints_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    if let Err(rejection) = check_scope(&state.project, &session_id) {
        return json_response::<()>(status_of(rejection), None);
    }
    let checkpoints = resume_session(&state.project, &session_id)
        .map(|resumed| {
            resumed
                .turns
                .iter()
                .enumerate()
                .map(|(idx, turn)| CheckpointEntrySummary {
                    index: idx + 1,
                    prompt_preview: turn.input.chars().take(80).collect(),
                })
                .collect()
        })
        .unwrap_or_default();
    json_response(200, Some(CheckpointListResponse { checkpoints }))
}

/// 체크포인트 복원 핸들러. 토큰·범위 검증 후 요청 플래그에 따라 실제 복원 수행.
pub(super) async fn restore_checkpoint_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    if let Err(rejection) = check_scope(&state.project, &session_id) {
        return json_response::<()>(status_of(rejection), None);
    }
    let req = match serde_json::from_str::<CheckpointRestoreRequest>(&body) {
        Ok(req) if req.restore_code || req.restore_conversation => req,
        _ => return json_response::<()>(status_of(Rejection::BodyRejected), None),
    };
    let code_restored = if req.restore_code {
        let store_dir = shadow_dir_for(&state.config_dir, &state.project);
        shadow::restore(&store_dir, &state.project)
    } else {
        false
    };
    let popped = if req.restore_conversation {
        pop_last_turn(&state.project, &session_id)
    } else {
        None
    };
    let conversation_restored = popped.is_some();
    let restored_prompt = popped.map(|turn| turn.input);
    json_response(
        200,
        Some(CheckpointRestoreResponse {
            code_restored,
            conversation_restored,
            restored_prompt,
        }),
    )
}
