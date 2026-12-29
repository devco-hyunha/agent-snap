//! 모델 목록 조회 라우트 핸들러. API 키와 엔드포인트 주소는 절대 포함하지 않음.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::helpers::json_response;
use crate::server::listener::routes::models_types::ModelSummary;
use crate::server::listener::routes::models_types::ModelsListResponse;
use crate::server::listener::routes::state::AppState;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::status_of;

/// 모델 목록 조회 핸들러. 토큰 인증 후 설정된 모델 요약만 반환.
pub(super) async fn list_models_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    if let Err(rejection) = check_token(header_of(&headers), state.token.token()) {
        return json_response::<()>(status_of(rejection), None);
    }
    let models = state
        .config
        .endpoints
        .iter()
        .flat_map(|ep| {
            ep.models.iter().map(move |m| ModelSummary {
                name: m.name.clone(),
                id: m.id.clone(),
                endpoint: ep.name.clone(),
                context_window: m.context_window,
            })
        })
        .collect();
    json_response(200, Some(ModelsListResponse { models }))
}
