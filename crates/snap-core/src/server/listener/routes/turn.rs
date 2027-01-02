//! 턴 실행 라우트 핸들러. 동기 `turn`과 비동기 즉시 수락 `turn_async`(202)를 제공.

use std::sync::Arc;

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::Response;

use crate::consts::server::TURN_ACCEPTED_STATUS;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::state::AppState;
use crate::server::listener::routes::turn_guard::ActiveTurnGuard;
use crate::server::session::RouterContext;
use crate::server::session::TurnRouteMaterials;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::server::session::turn_body::parse_turn_body;
use crate::server::session::turn_route;
use crate::server::session::turn_run::TurnRunMaterials;
use crate::server::session::turn_run::run_and_store_turn_with_prompts;
use crate::server::stream::live_contract::LiveEvent;

/// 동기 턴 실행 핸들러. 기존 통합 테스트 및 동기 호출 호환용.
pub(super) async fn turn_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let ctx = RouterContext {
        token: state.token.token().clone(),
    };
    let project = state.workspace.project_for_session(&session_id);
    let effective_config = state.runtime_settings.effective_config(&state.config);
    let _sleep_guard =
        crate::server::sleep::SleepGuard::acquire(effective_config.agent.prevent_sleep);
    let outcome = turn_route(
        &ctx,
        header_of(&headers),
        &session_id,
        &body,
        &TurnRouteMaterials {
            project_dir: &project,
            config: &effective_config,
            config_dir: &state.config_dir,
            live: Arc::clone(&state.live),
            approval: Arc::clone(&state.board),
            interrupts: Arc::clone(&state.interrupts),
            queues: Arc::clone(&state.queues),
        },
    )
    .await;
    json_response(outcome.status, outcome.body)
}

/// 비동기 턴 수락 핸들러. 인증·본문·범위·동시성 검증 후 백그라운드 실행하고 즉시 202 반환.
pub(super) async fn turn_async_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let parsed = match parse_turn_body(&body) {
        Ok(parsed) => parsed,
        Err(_) => return json_response::<()>(status_of(Rejection::BodyRejected), None),
    };
    let project = state.workspace.project_for_session(&session_id);
    if let Err(rejection) = check_scope(&project, &session_id) {
        return json_response::<()>(status_of(rejection), None);
    }
    let Some(turn_guard) = ActiveTurnGuard::try_acquire(&session_id) else {
        return json_response::<()>(409, None);
    };
    let sid = session_id.clone();
    tokio::spawn(async move {
        let _guard = turn_guard;
        let effective_config = state.runtime_settings.effective_config(&state.config);
        let _sleep_guard =
            crate::server::sleep::SleepGuard::acquire(effective_config.agent.prevent_sleep);
        let materials = TurnRunMaterials {
            config: &effective_config,
            config_dir: &state.config_dir,
            working_dir: &project,
            board: Arc::clone(&state.live),
            approval: Arc::clone(&state.board),
            interrupts: Arc::clone(&state.interrupts),
            queues: Arc::clone(&state.queues),
        };
        if run_and_store_turn_with_prompts(&materials, &sid, &parsed, Some(&state.prompts))
            .await
            .is_err()
        {
            // 준비·저장 실패 시에도 종료 이벤트를 발행해 UI가 영구 대기에 빠지지 않게 함.
            state.live.push(&sid, LiveEvent::SessionEnd);
        }
    });
    let payload = serde_json::json!({ "session_id": session_id, "accepted": true });
    let status = StatusCode::from_u16(TURN_ACCEPTED_STATUS).unwrap_or(StatusCode::ACCEPTED);
    (
        status,
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        payload.to_string(),
    )
        .into_response()
}
