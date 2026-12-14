//! Axum 라우터 배선. 라우트 5종 함수를 경로에 붙이고 요청을 신호로 바꿔 부름.
//! 신호 변환 정본(`session`·`stream`·`approval`)은 복사하지 않고 그대로 부름(결정 77·78).
//! 경로 표는 이 조립 파일만 맡고, 서버 모듈은 신호 변환 정본을 유지함.

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::response::Response;
use axum::routing::get;
use axum::routing::post;

use crate::server::approval::ApprovalBoard;
use crate::server::approval::routes::decision_route;
use crate::server::approval::routes::waiting_route;
use crate::server::approval::types::ApprovalContext;
use crate::server::listener::reply::sse_response;
use crate::server::listener::reply::status_response;
use crate::server::listener::token::TokenPolicy;
use crate::server::session::RouterContext;
use crate::server::session::continue_route;
use crate::server::session::session_route;
use crate::server::stream::StreamContext;
use crate::server::stream::stream_route;

/// 라우터가 매 요청에 넘기는 상태. 토큰 정책과 승인 대기 목록 창구, 프로젝트 폴더를 함께 담음.
#[derive(Clone)]
pub struct AppState {
    /// 토큰 수명 정책. 요청마다 현재 토큰을 읽음.
    pub token: Arc<TokenPolicy>,

    /// 승인 대기 목록 창구. 요청마다 열쇠를 읽고 결정을 정함.
    pub board: Arc<ApprovalBoard>,

    /// 세션을 확인할 프로젝트 폴더. 점화 설정에서 받아 그대로 씀.
    pub project: PathBuf,
}

/// 5종 라우터에 요청 상태를 얹어 조립함. 진입 조립에서만 부르고 신호 변환은 정본 함수가 맡음.
pub fn make_router() -> Router<AppState> {
    Router::<AppState>::new()
        .route(
            crate::consts::server::SESSION_ROUTE_PATH,
            get(session_handler),
        )
        .route(
            crate::consts::server::CONTINUE_ROUTE_PATH,
            post(continue_handler),
        )
        .route(
            crate::consts::server::STREAM_ROUTE_PATH,
            get(stream_handler),
        )
        .route(
            crate::consts::server::WAITING_ROUTE_PATH,
            get(waiting_handler),
        )
        .route(
            crate::consts::server::DECISION_ROUTE_PATH,
            post(decision_handler),
        )
}

/// 지목 라우트 핸들러. 세션 ID 경로 인자와 토큰 헤더를 정본 함수에 넘김.
async fn session_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = session_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &session_id,
        &state.project,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 이어 가기 라우트 핸들러. 본문을 그대로 정본 함수에 넘김.
async fn continue_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let outcome = continue_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &session_id,
        &body,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 표시 스트림 라우트 핸들러. 결과를 SSE 서식 이벤트로 실어 보냄.
async fn stream_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = stream_route(
        &StreamContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &session_id,
        &state.project,
    );
    sse_response(outcome.status, &outcome.events)
}

/// 승인 대기 목록 라우트 핸들러.
async fn waiting_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let outcome = waiting_route(
        &ApprovalContext {
            token: state.token.token().clone(),
            board: Arc::clone(&state.board),
        },
        header_of(&headers),
    );
    sse_response(outcome.status, &outcome.events)
}

/// 승인 결정 라우트 핸들러. 열쇠 경로 인자와 본문을 정본 함수에 넘김.
async fn decision_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    body: String,
) -> Response {
    let outcome = decision_route(
        &ApprovalContext {
            token: state.token.token().clone(),
            board: Arc::clone(&state.board),
        },
        header_of(&headers),
        &key,
        &body,
    );
    sse_response(outcome.status, &outcome.events)
}

/// 헤더에서 토큰 문자열을 꺼냄. 형식이 맞지 않으면 없음.
fn header_of(headers: &HeaderMap) -> Option<&str> {
    headers.get(AUTHORIZATION)?.to_str().ok()
}
