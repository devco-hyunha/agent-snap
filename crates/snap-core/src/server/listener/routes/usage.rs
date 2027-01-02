//! 세션 누적 토큰·추정 비용·예산 상한 조회 라우트(`GET /sessions/{id}/usage`).

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::reply::status_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::session::ModelPricing;
use crate::session::pricing_of;
use crate::session::resume_session;
use crate::session::summarize_session_cost;

/// 세션 누적 토큰·추정 비용·예산 상한 JSON 반환.
pub(super) async fn session_usage_handler(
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
    let pricing = state
        .config
        .endpoints
        .first()
        .and_then(|e| e.models.first())
        .map_or_else(ModelPricing::default, pricing_of);
    let summary = summarize_session_cost(&resumed.turns, pricing, state.config.agent.max_cost);
    status_response(200, serde_json::json!(summary))
}
