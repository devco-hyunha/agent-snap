//! Axum 라우터 배선. 라우트 5종 함수를 경로에 붙이고 요청을 신호로 바꿔 부름.
//! 신호 변환 정본(`session`·`stream`·`approval`)은 복사하지 않고 그대로 부름.

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::response::Response;
use axum::routing::delete;
use axum::routing::get;
use axum::routing::patch;
use axum::routing::post;
use axum::routing::put;

use crate::config::types::Config;
use crate::server::approval::ApprovalBoard;
use crate::server::approval::entry::EntryState;
use crate::server::approval::routes::decision_route;
use crate::server::approval::routes::session_approval_route;
use crate::server::approval::routes::waiting_route;
use crate::server::approval::types::ApprovalContext;
use crate::server::approval::types::ReplyContext;
use crate::server::diff::board::CommentBoard;
use crate::server::diff::routes::comments_post_route;
use crate::server::diff::routes::comments_route;
use crate::server::diff::routes::diff_route;
use crate::server::diff::types::SessionQuery;
use crate::server::files::routes::files_route;
use crate::server::files::types::FilesQuery;
use crate::server::listener::reply::sse_response;
use crate::server::listener::reply::status_response;
use crate::server::listener::token::TokenPolicy;
use crate::server::session::InterruptBoard;
use crate::server::session::QueueBoard;
use crate::server::session::RouterContext;
use crate::server::session::TurnRouteMaterials;
use crate::server::session::archive_session_route;
use crate::server::session::continue_route;
use crate::server::session::create_session_route;
use crate::server::session::interrupt_route;
use crate::server::session::interrupt_types::InterruptContext;
use crate::server::session::list_sessions_route;
use crate::server::session::queue_delete_route;
use crate::server::session::queue_route;
use crate::server::session::queue_types::QueueContext;
use crate::server::session::queue_update_route;
use crate::server::session::read_settings_route;
use crate::server::session::rename_session_route;
use crate::server::session::session_route;
use crate::server::session::turn_route;
use crate::server::session::write_settings_route;
use crate::server::side::routes::side_get_route;
use crate::server::side::routes::side_post_route;
use crate::server::side::run::SideRunMaterials;
use crate::server::stream::LiveBoard;
use crate::server::stream::StreamContext;
use crate::server::stream::live_contract::LiveEvent;
use crate::server::stream::live_stream_route;
use crate::server::stream::stream_route;
use crate::server::terminal::bridge::terminal_ws_route;
use crate::tools::Approval;

/// 라우터가 매 요청에 넘기는 상태. 토큰 정책과 승인 대기 목록 창구, 프로젝트 폴더,
/// 턴 실실행 재료(설정·설정 폴더)를 함께 담음.
#[derive(Clone)]
pub struct AppState {
    /// 토큰 수명 정책. 요청마다 현재 토큰을 읽음.
    pub token: Arc<TokenPolicy>,

    /// 승인 대기 목록 창구. 요청마다 열쇠를 읽고 결정을 정함.
    pub board: Arc<ApprovalBoard>,

    /// 세션을 확인할 프로젝트 폴더. 점화 설정에서 받아 그대로 씀.
    pub project: PathBuf,

    /// 프로그램 설정. 턴 실실행에 씀.
    pub config: Arc<Config>,

    /// 사용자 설정 폴더 경로. 턴 실실행에 씀.
    pub config_dir: PathBuf,

    /// 실행 중 쌓인 실시간 이벤트 자리. 턴 실행이 쌓고 스트림이 읽음.
    pub live: Arc<LiveBoard>,

    /// 세션별 interrupt 표시 자리. interrupt 요청이 세우고 턴 실행이 읽음.
    pub interrupts: Arc<InterruptBoard>,

    /// 세션별 중간 지시 큐 자리. 지시 요청이 쌓고 턴 실행이 가져감.
    pub queues: Arc<QueueBoard>,

    /// 인라인 코멘트 인메모리 보관. diff 라인 코멘트가 세션별로 쌓이고 조회됨.
    pub comments: Arc<CommentBoard>,
}

/// 라우터에 요청 상태를 얹어 조립함. 진입 조립에서만 부르고 신호 변환은 정본 함수가 맡음.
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
            crate::consts::server::SESSION_LIST_ROUTE_PATH,
            get(list_handler),
        )
        .route(
            crate::consts::server::SESSION_CREATE_ROUTE_PATH,
            post(create_handler),
        )
        .route(crate::consts::server::TURN_ROUTE_PATH, post(turn_handler))
        .route(
            crate::consts::server::STREAM_ROUTE_PATH,
            get(stream_handler),
        )
        .route(
            crate::consts::server::LIVE_STREAM_ROUTE_PATH,
            get(live_stream_handler),
        )
        .route(
            crate::consts::server::WAITING_ROUTE_PATH,
            get(waiting_handler),
        )
        .route(
            crate::consts::server::DECISION_ROUTE_PATH,
            post(decision_handler),
        )
        .route(
            crate::consts::server::SESSION_APPROVAL_ROUTE_PATH,
            post(session_approval_handler),
        )
        .route(
            crate::consts::server::SESSION_INTERRUPT_ROUTE_PATH,
            post(interrupt_handler),
        )
        .route(
            crate::consts::server::SESSION_QUEUE_ROUTE_PATH,
            post(queue_handler),
        )
        .route(
            crate::consts::server::SESSION_QUEUE_ITEM_ROUTE_PATH,
            put(queue_update_handler),
        )
        .route(
            crate::consts::server::SESSION_QUEUE_ITEM_ROUTE_PATH,
            delete(queue_delete_handler),
        )
        .route(
            crate::consts::server::APPROVALS_LIST_ROUTE_PATH,
            get(waiting_handler),
        )
        .route(
            crate::consts::server::SESSION_RENAME_ROUTE_PATH,
            patch(rename_handler),
        )
        .route(
            crate::consts::server::SESSION_ARCHIVE_ROUTE_PATH,
            delete(archive_handler),
        )
        .route(
            crate::consts::server::SETTINGS_READ_ROUTE_PATH,
            get(read_settings_handler),
        )
        .route(
            crate::consts::server::SETTINGS_WRITE_ROUTE_PATH,
            post(write_settings_handler),
        )
        .route(
            crate::consts::server::TERMINAL_WS_ROUTE_PATH,
            get(terminal_ws_route),
        )
        .route(crate::consts::server::FILES_ROUTE_PATH, get(files_handler))
        .route(crate::consts::server::DIFF_ROUTE_PATH, get(diff_handler))
        .route(
            crate::consts::server::COMMENTS_ROUTE_PATH,
            get(comments_list_handler),
        )
        .route(
            crate::consts::server::COMMENTS_ROUTE_PATH,
            post(comments_post_handler),
        )
        .route(
            crate::consts::server::SIDE_CHAT_ROUTE_PATH,
            get(side_get_handler),
        )
        .route(
            crate::consts::server::SIDE_CHAT_ROUTE_PATH,
            post(side_post_handler),
        )
        .layer(axum::middleware::from_fn_with_state(
            (),
            |req: axum::extract::Request, next: axum::middleware::Next| async move {
                use axum::http::{HeaderValue, header};

                let origin = req
                    .headers()
                    .get(header::ORIGIN)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("")
                    .to_string();

                let mut res = next.run(req).await;
                res.headers_mut().insert(
                    header::ACCESS_CONTROL_ALLOW_ORIGIN,
                    HeaderValue::from_str(&origin).unwrap_or(HeaderValue::from_static("*")),
                );
                res
            },
        ))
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

/// 세션 목록 조회 라우트 핸들러. 토큰 확인 뒤 프로젝트 폴더의 세션 목록을 돌려줌.
async fn list_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let outcome = list_sessions_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &state.project,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 새 세션 생성 라우트 핸들러. 토큰 확인 뒤 세션 파일을 만듦.
async fn create_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let outcome = create_session_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &state.project,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 턴 실행 라우트 핸들러. 본문을 정본 함수에 넘겨 턴을 실제로 돌림.
async fn turn_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let outcome = turn_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &session_id,
        &body,
        &TurnRouteMaterials {
            project_dir: &state.project,
            config: &state.config,
            config_dir: &state.config_dir,
            live: Arc::clone(&state.live),
            approval: Arc::clone(&state.board),
            interrupts: Arc::clone(&state.interrupts),
            queues: Arc::clone(&state.queues),
        },
    )
    .await;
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

/// 실시간 세션 스트림 라우트 핸들러. 쌓인 실행 중 이벤트를 SSE 서식으로 실어 보냄.
/// `Last-Event-ID` 헤더가 있으면 그 이후만 보냄(재연결 복구).
async fn live_stream_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = live_stream_route(
        &crate::server::stream::types::LiveContext {
            token: state.token.token(),
            board: &state.live,
        },
        header_of(&headers),
        headers
            .get(crate::consts::server::LAST_EVENT_ID_HEADER)
            .and_then(|value| value.to_str().ok()),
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
    // 결정 이벤트를 라이브 보드에 쌓아 스트림 재연결 시 카드 상태를 복원하게 함.
    push_decision_to_live(&state, &key);
    sse_response(outcome.status, &outcome.events)
}

/// 세션 단위 승인 회신 라우트 핸들러. 토큰·접근 범위 뒤 그 세션의 대기 중 건에 결정을 정함.
async fn session_approval_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let outcome = session_approval_route(
        &ReplyContext {
            token: state.token.token(),
            board: &state.board,
            project_dir: &state.project,
        },
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    push_decision_to_live(&state, &session_id);
    sse_response(outcome.status, &outcome.events)
}

/// 결정 결과를 라이브 보드에 쌓음. 재연결 클라이언트가 결정 상태를 다시 받도록 함.
fn push_decision_to_live(state: &AppState, key_or_session: &str) {
    let (session_id, approved) = if let Some(session) = state.board.session_of(key_or_session) {
        let approved = matches!(
            state.board.state_of(key_or_session),
            Some(EntryState::Decided(Approval::Approved))
        );
        (session, approved)
    } else if let Some((key, approval)) = state.board.last_decided_of(key_or_session) {
        let session = state.board.session_of(&key).unwrap_or_default();
        (session, approval.is_allowed())
    } else {
        return;
    };
    if session_id.is_empty() {
        return;
    }
    state.live.push(
        &session_id,
        LiveEvent::ApprovalDecision {
            key: key_or_session.to_owned(),
            approved,
        },
    );
}

/// interrupt 라우트 핸들러. 토큰·접근 범위 뒤 interrupt 표시를 세우고 멈춘 지점을 저장함.
async fn interrupt_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = interrupt_route(
        &InterruptContext {
            token: state.token.token(),
            interrupts: &state.interrupts,
            live: &state.live,
        },
        header_of(&headers),
        &session_id,
        &state.project,
    );
    let body = serde_json::json!({
        "session_id": session_id,
        "interrupted": outcome.rejection.is_none(),
    });
    status_response(outcome.status, body)
}

/// 중간 지시 라우트 핸들러. 토큰·접근 범위 뒤 지시를 큐에 쌓음.
async fn queue_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let outcome = queue_route(
        &QueueContext {
            token: state.token.token(),
            queues: &state.queues,
            live: &state.live,
            depth: state.config.agent.queue_depth,
        },
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    let body = serde_json::json!({
        "session_id": session_id,
        "queued": outcome.rejection.is_none(),
        "reason": outcome.reason,
    });
    status_response(outcome.status, body)
}

/// 큐 지시 수정 라우트 핸들러. 해당 인덱스 지시를 새 메시지로 바꿈.
async fn queue_update_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((session_id, index)): Path<(String, usize)>,
    body: String,
) -> Response {
    let outcome = queue_update_route(
        &QueueContext {
            token: state.token.token(),
            queues: &state.queues,
            live: &state.live,
            depth: state.config.agent.queue_depth,
        },
        header_of(&headers),
        &session_id,
        index,
        &state.project,
        &body,
    );
    let body = serde_json::json!({
        "session_id": session_id,
        "updated": outcome.rejection.is_none(),
    });
    status_response(outcome.status, body)
}

/// 큐 지시 취소 라우트 핸들러. 해당 인덱스 지시를 큐에서 뺌.
async fn queue_delete_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((session_id, index)): Path<(String, usize)>,
) -> Response {
    let outcome = queue_delete_route(
        &QueueContext {
            token: state.token.token(),
            queues: &state.queues,
            live: &state.live,
            depth: state.config.agent.queue_depth,
        },
        header_of(&headers),
        &session_id,
        index,
        &state.project,
    );
    let body = serde_json::json!({
        "session_id": session_id,
        "removed": outcome.rejection.is_none(),
    });
    status_response(outcome.status, body)
}

/// 세션 이름 변경 라우트 핸들러. 메타데이터 파일에 이름을 씀.
async fn rename_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let outcome = rename_session_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &session_id,
        &state.project,
        &body,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 세션 아카이브 라우트 핸들러. 세션 파일을 아카이브 폴더로 옮김.
async fn archive_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = archive_session_route(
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

/// 설정 조회 라우트 핸들러. 적용된 큐 깊이를 싣음.
async fn read_settings_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let outcome = read_settings_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &state.project,
        state.config.agent.queue_depth,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 설정 쓰기 라우트 핸들러. 큐 깊이를 받아 설정 파일에 씀.
async fn write_settings_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let outcome = write_settings_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &body,
        &state.project,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 헤더에서 토큰 문자열을 꺼냄. 형식이 맞지 않으면 없음.
fn header_of(headers: &HeaderMap) -> Option<&str> {
    headers.get(AUTHORIZATION)?.to_str().ok()
}

/// 파일 조회 라우트 핸들러. 토큰과 경로 가드 뒤 항목 목록이나 파일 내용을 돌려줌.
async fn files_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FilesQuery>,
) -> Response {
    let outcome = files_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &state.project,
        &query,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// diff 조회 라우트 핸들러. 토큰 확인 뒤 워킹 트리 변경을 파일별 diff로 돌려줌.
async fn diff_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let outcome = diff_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &state.project,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 코멘트 조회 라우트 핸들러. 세션 쿼리와 토큰 확인 뒤 해당 세션 코멘트를 돌려줌.
async fn comments_list_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SessionQuery>,
) -> Response {
    let outcome = comments_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &state.comments,
        &query.session_id,
    );
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}

/// 코멘트 등록 라우트 핸들러. 본문을 정본 함수에 넘겨 보관소에 쌓고 세션 큐에 주입함.
async fn comments_post_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let status = comments_post_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &state.comments,
        &state.queues,
        state.config.agent.queue_depth,
        &body,
    );
    let json = serde_json::json!({ "stored": status == 200 });
    status_response(status, json)
}

/// 사이드 채팅 조회 라우트 핸들러. 토큰·범위 확인 뒤 별도 스레드의 메시지 목록을 돌려줌.
async fn side_get_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Response {
    let outcome = side_get_route(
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

/// 사이드 채팅 전송 라우트 핸들러. 메시지를 저장하고 모델을 한 번 돌려 새 메시지를 돌려줌.
async fn side_post_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: String,
) -> Response {
    let outcome = side_post_route(
        &RouterContext {
            token: state.token.token().clone(),
        },
        header_of(&headers),
        &session_id,
        &SideRunMaterials {
            project_dir: &state.project,
            config: &state.config,
            config_dir: &state.config_dir,
        },
        &body,
    )
    .await;
    let body = outcome
        .body
        .map(|body| serde_json::to_value(&body).unwrap_or_default())
        .unwrap_or_default();
    status_response(outcome.status, body)
}
