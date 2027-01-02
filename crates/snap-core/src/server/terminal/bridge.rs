//! 터미널 WebSocket 브리지. 인증 확인, 메시지 펌프, 연결 해제 때 PTY 정리를 맡음.

use std::io::Read;

use axum::body::Bytes;
use axum::extract::State;
use axum::extract::ws::Message;
use axum::extract::ws::WebSocket;
use axum::extract::ws::WebSocketUpgrade;
use axum::http::HeaderMap;
use axum::http::Uri;
use axum::http::header;
use axum::response::IntoResponse;
use axum::response::Response;

use crate::consts::server::TERMINAL_TOKEN_QUERY;
use crate::server::auth::check::TokenDecision;
use crate::server::auth::token_decision;
use crate::server::listener::routes::AppState;
use crate::server::listener::routes::cors::is_allowed_origin;
use crate::server::terminal::pty::PtySession;
use crate::server::terminal::types::ClientCommand;

/// 출력 전달 큐 깊이. 클라이언트 소비가 빠르므로 작은 버퍼로 충분함.
const OUTPUT_QUEUE_DEPTH: usize = 64;

/// 출력 읽기 한 번에 읽는 바이트 수. 4KB 단위.
const OUTPUT_READ_BYTES: usize = 4096;

/// 터미널 WebSocket 라우트. 허용 출처와 쿼리 토큰이 일치해야 통과함.
pub async fn terminal_ws_route(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    if !origin_allowed(&headers) {
        return axum::http::StatusCode::FORBIDDEN.into_response();
    }
    if !query_token_allowed(uri.query(), state.token.token().expose()) {
        return axum::http::StatusCode::UNAUTHORIZED.into_response();
    }
    let project = state.workspace.current();
    let shutdown = state.shutdown.clone();
    ws.on_upgrade(move |socket| serve_terminal(socket, project, shutdown))
}

/// WebSocket 업그레이드 요청의 `Origin` 헤더 허용 여부 판별.
/// 헤더가 없으면 비브라우저 클라이언트로 보고 통과하며, 2개 이상이거나 허용 목록 밖이면 거부.
pub fn origin_allowed(headers: &HeaderMap) -> bool {
    let mut origins = headers.get_all(header::ORIGIN).iter();
    let Some(first) = origins.next() else {
        return true;
    };
    if origins.next().is_some() {
        return false;
    }
    first.to_str().is_ok_and(is_allowed_origin)
}

/// 쿼리 토큰과 기대 토큰을 비교함. 기대 토큰이 비어 있으면 인증 없이 통과.
pub fn query_token_allowed(query: Option<&str>, expected: &str) -> bool {
    if expected.is_empty() {
        return true;
    }
    let given = query
        .and_then(|q| {
            q.split('&').find_map(|pair| {
                let (key, value) = pair.split_once('=')?;
                (key == TERMINAL_TOKEN_QUERY).then_some(value)
            })
        })
        .unwrap_or("");
    token_decision(given, expected) == TokenDecision::Allow
}

/// WebSocket 연결 1개 = PTY 세션 1개. 펌프가 끝나면 세션이 드롭되어 프로세스가 정리됨.
async fn serve_terminal(
    mut socket: WebSocket,
    project_dir: std::path::PathBuf,
    shutdown: tokio_util::sync::CancellationToken,
) {
    let Ok(mut session) = PtySession::spawn_in(Some(&project_dir)) else {
        return;
    };
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Bytes>(OUTPUT_QUEUE_DEPTH);

    let reader = match session.reader() {
        Ok(reader) => reader,
        Err(_) => return,
    };
    // PTY 읽기는 블로킹이라 백그라운드 스레드에서 돌리고 채널로 넘김.
    tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        let mut buffer = [0u8; OUTPUT_READ_BYTES];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    if tx
                        .blocking_send(Bytes::from(buffer[..read].to_vec()))
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    });

    // 같은 소켓을 두 곳에서 못 써서 출력은 한 번에 한 청크씩 대기 자리로 넘겨 보냄.
    let mut pending: Option<Bytes> = None;
    loop {
        if let Some(chunk) = pending.take()
            && socket.send(Message::Binary(chunk)).await.is_err()
        {
            break;
        }
        let continue_pumping = tokio::select! {
            _ = shutdown.cancelled() => false,
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => apply_command(&mut session, &text),
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => false,
                    _ => true,
                }
            }
            output = rx.recv() => {
                match output {
                    Some(chunk) => {
                        pending = Some(chunk);
                        true
                    }
                    None => false,
                }
            }
        };
        if !continue_pumping {
            break;
        }
    }

    session.kill();
}

/// 클라이언트 명령 한 건을 적용함. 해석 실패는 무시하고 연결은 유지함.
fn apply_command(session: &mut PtySession, text: &str) -> bool {
    match serde_json::from_str::<ClientCommand>(text) {
        Ok(ClientCommand::Input { data }) => session.write_input(&data).is_ok(),
        Ok(ClientCommand::Resize { cols, rows }) => session.resize(cols, rows).is_ok(),
        Err(_) => true,
    }
}
