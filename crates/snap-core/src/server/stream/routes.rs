//! 스트리밍 표시 라우트 진입. 요청 신호를 받아 가드를 거친 뒤 04-1 이어 가기를 부르고,
//! 턴 출력을 표시 신호로 바꿔 SSE 서식 이벤트 목록으로 돌려줌.
//! 확인 순서: 토큰 인증 → 접근 범위(결정 69) → 04-1 이어 가기 → 표시 변환.
//! 리스너 점화·Axum 배선은 범위 밖이고 신호(인자→결과) 함수만 둠.

use std::path::Path;

use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::server::stream::format::format_signals;
use crate::server::stream::types::FormattedEvent;
use crate::server::stream::types::Signal;
use crate::server::stream::types::StreamContext;
use crate::server::stream::types::StreamOutcome;
use crate::session::StoredTurn;
use crate::session::resume_session;

/// 표시 스트림 라우트. 토큰 인증·접근 범위 뒤 세션을 이어 가기 결과를
/// 델타 표시 스트림으로 노출.
#[must_use]
pub fn stream_route(
    context: &StreamContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
) -> StreamOutcome {
    let guarded = check_token(header_value, &context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    match guarded {
        Ok(()) => match resume_session(project_dir, session_id) {
            Ok(resumed) => allowed(events_of(&resumed.turns)),
            Err(_) => rejected(Rejection::ReadFailed),
        },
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

/// 이어 간 턴 출력을 표시 신호로 바꾸고 서식 이벤트로 정함.
/// 턴마다 한 줄씩 `delta`로 싣고 마지막에 `end`(빈 델타)를 붙임.
fn events_of(turns: &[StoredTurn]) -> Vec<FormattedEvent> {
    format_signals(turn_signals(turns), 1)
}

/// 턴 출력 줄을 델타 신호로 만들고 마지막에 종료 신호를 붙임.
fn turn_signals(turns: &[StoredTurn]) -> Vec<Signal> {
    let mut signals: Vec<Signal> = Vec::new();
    for turn in turns {
        for line in turn.output.lines() {
            signals.push(Signal::Delta {
                payload: line.to_owned(),
            });
        }
    }
    signals.push(Signal::End {
        finish_reason: None,
        delta: crate::llm::Delta::default(),
    });
    signals
}
