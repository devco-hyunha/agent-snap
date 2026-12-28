//! 승인 대기·열쇠 결정·세션 회신 라우트 핸들러.
//! 결정 성공(200)일 때만 라이브 보드에 결정 이벤트 기록.

use std::sync::Arc;

use axum::extract::Path;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;

use crate::server::approval::entry::EntryState;
use crate::server::approval::routes::decision_route;
use crate::server::approval::routes::session_approval_route;
use crate::server::approval::routes::waiting_route;
use crate::server::approval::types::ApprovalContext;
use crate::server::approval::types::ReplyContext;
use crate::server::listener::reply::sse_response;
use crate::server::listener::routes::helpers::header_of;
use crate::server::listener::routes::state::AppState;
use crate::server::stream::live_contract::LiveEvent;
use crate::tools::Approval;

/// 승인 대기 목록 핸들러.
pub(super) async fn waiting_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let outcome = waiting_route(&approval_ctx(&state), header_of(&headers));
    sse_response(outcome.status, &outcome.events)
}

/// 승인 열쇠 결정 핸들러. 성공(200) 시에만 라이브 결정 이벤트 발행.
pub(super) async fn decision_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    body: String,
) -> Response {
    let outcome = decision_route(&approval_ctx(&state), header_of(&headers), &key, &body);
    if outcome.status == 200 {
        push_decision_to_live(&state, &key);
    }
    sse_response(outcome.status, &outcome.events)
}

/// 세션 단위 승인 회신 핸들러. 성공(200) 시에만 라이브 결정 이벤트 발행.
pub(super) async fn session_approval_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let ctx = ReplyContext {
        token: state.token.token(),
        board: &state.board,
        project_dir: &state.project,
    };
    let outcome = session_approval_route(
        &ctx,
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    if outcome.status == 200 {
        push_decision_to_live(&state, &session_id);
    }
    sse_response(outcome.status, &outcome.events)
}

/// 공유 상태에서 승인 컨텍스트 조립.
fn approval_ctx(state: &AppState) -> ApprovalContext {
    ApprovalContext {
        token: state.token.token().clone(),
        board: Arc::clone(&state.board),
    }
}

/// 결정 결과를 라이브 보드에 기록. 재연결 시 카드 상태 복원용.
fn push_decision_to_live(state: &AppState, key_or_session: &str) {
    let resolved = state
        .board
        .session_of(key_or_session)
        .map(|session| {
            let approved = matches!(
                state.board.state_of(key_or_session),
                Some(EntryState::Decided(Approval::Approved))
            );
            (session, approved)
        })
        .or_else(|| {
            let (key, approval) = state.board.last_decided_of(key_or_session)?;
            Some((state.board.session_of(&key)?, approval.is_allowed()))
        });
    let Some((session_id, approved)) = resolved.filter(|(s, _)| !s.is_empty()) else {
        return;
    };
    let event = LiveEvent::ApprovalDecision {
        key: key_or_session.to_owned(),
        approved,
    };
    state.live.push(&session_id, event);
}
