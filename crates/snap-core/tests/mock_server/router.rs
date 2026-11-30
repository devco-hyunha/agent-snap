//! 모의 서버 라우터. 요청을 받아 응답하는 경로와 핸들러.
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::extract::State;
use axum::response::Response;
use tokio::time::sleep;

use crate::recorder::record_request;
use crate::response::build_response;
use crate::script::StreamStop;
use crate::state::ServerState;

/// 요청을 받아 응답하는 라우터. 모든 경로를 같은 핸들러로 처리.
pub fn build_router(state: Arc<ServerState>) -> Router {
    Router::new().fallback(handle).with_state(state)
}

/// 요청 기록 뒤 스크립트대로 응답. Cut·Drop은 응답 후 서버 종료.
/// Abort여도 서버는 다음 요청을 받음.
async fn handle(State(state): State<Arc<ServerState>>, request: Request) -> Response {
    let script = state.take_script();
    let recorded = record_request(request).await;
    state.log.push(recorded);
    sleep(script.header.wait()).await;
    let response = build_response(&script);
    if matches!(script.stop, StreamStop::Cut | StreamStop::Drop) {
        state.cancel_shutdown();
    }
    response
}
