//! 실시간 세션 스트림 라우트 진입. 토큰 인증·접근 범위 뒤 세션에 쌓인 실행 중 이벤트를
//! SSE 서식 이벤트로 내보냄(확인 순서: 토큰 인증 → 접근 범위 → 재연결 커서 읽기 → 쌓인 이벤트 고르기).

use std::path::Path;

use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::server::stream::live_cursor::after_cursor;
use crate::server::stream::live_format::format_live_events;
use crate::server::stream::live_header::last_event_id;
use crate::server::stream::types::FormattedEvent;
use crate::server::stream::types::LiveContext;
use crate::server::stream::types::StreamOutcome;

/// 실시간 세션 스트림 라우트. 토큰 인증·접근 범위 뒤 그 세션에 쌓인 이벤트 중
/// `Last-Event-ID` 커서 이후만 서식으로 실음. 헤더가 없으면 처음부터.
#[must_use]
pub fn live_stream_route(
    context: &LiveContext,
    header_value: Option<&str>,
    cursor_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
) -> StreamOutcome {
    let guarded = check_token(header_value, context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    match guarded {
        Ok(()) => {
            let (first_after, events) = context.board.rows_of(session_id);
            let (pending_after, pending) = match last_event_id(cursor_value) {
                Some(cursor) => after_cursor(cursor, first_after, &events),
                None => (first_after, events),
            };
            allowed(format_live_events(session_id, pending_after, &pending))
        }
        Err(rejection) => rejected(rejection),
    }
}

/// 통과 결과.
fn allowed(events: Vec<FormattedEvent>) -> StreamOutcome {
    StreamOutcome {
        status: 200,
        rejection: None,
        events,
    }
}

/// 거부 결과. 거부 구분별 상태 코드를 붙임.
fn rejected(rejection: Rejection) -> StreamOutcome {
    StreamOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
        events: Vec::new(),
    }
}
