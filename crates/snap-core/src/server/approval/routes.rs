//! 승인 요청 라우트 진입. `POST` 결정·대기 목록 조회·세션 단위 회신을 처리.

use crate::server::approval::board::DecideError;
use crate::server::approval::body::parse_decision_body;
use crate::server::approval::body::parse_decision_note;
use crate::server::approval::route_helpers::allowed;
use crate::server::approval::route_helpers::allowed_with_events;
use crate::server::approval::route_helpers::approval_of;
use crate::server::approval::route_helpers::decided_event;
use crate::server::approval::route_helpers::decided_events;
use crate::server::approval::route_helpers::record_allow_decision;
use crate::server::approval::route_helpers::rejected;
use crate::server::approval::route_helpers::session_rejection_of;
use crate::server::approval::types::ApprovalContext;
use crate::server::approval::types::ApprovalOutcome;
use crate::server::approval::types::ApprovalRejection;
use crate::server::approval::types::ApprovalSignal;
use crate::server::approval::types::ReplyContext;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;

/// 결정 라우트. 토큰 인증 뒤 본문을 해석하고 열쇠에 맞는 대기 건에 결정을 정함.
#[must_use]
pub fn decision_route(
    context: &ApprovalContext,
    header_value: Option<&str>,
    key: &str,
    body_text: &str,
) -> ApprovalOutcome {
    if check_token(header_value, &context.token).is_err() {
        return rejected(ApprovalRejection::AuthRejected, Vec::new());
    }
    let Ok(request) = parse_decision_body(body_text) else {
        return rejected(ApprovalRejection::BodyRejected, Vec::new());
    };
    let note = parse_decision_note(body_text);
    let info = context.board.entry_info(key);
    match context
        .board
        .decide_with_note(key, approval_of(request), note.clone())
    {
        Ok(given) => {
            record_allow_decision(request, info, note);
            allowed(vec![decided_event(key, given)])
        }
        Err(DecideError::AlreadyDecided(given)) => rejected(
            ApprovalRejection::AlreadyDecided,
            decided_events(key, given),
        ),
        Err(DecideError::NotFound) => rejected(ApprovalRejection::NotFound, Vec::new()),
    }
}

/// 대기 중 승인 요청 목록을 통보 이벤트로 바꿈.
#[must_use]
pub fn waiting_route(context: &ApprovalContext, header_value: Option<&str>) -> ApprovalOutcome {
    if check_token(header_value, &context.token).is_err() {
        return rejected(ApprovalRejection::AuthRejected, Vec::new());
    }
    let signals = context
        .board
        .pending()
        .into_iter()
        .map(|(key, description)| ApprovalSignal::Waiting { key, description })
        .collect();
    allowed_with_events(signals)
}

/// 세션 단위 승인 회신 라우트.
#[must_use]
pub fn session_approval_route(
    context: &ReplyContext<'_>,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &std::path::Path,
    body_text: &str,
) -> ApprovalOutcome {
    let guarded = check_token(header_value, context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(session_rejection_of(rejection), Vec::new());
    }
    let Ok(request) = parse_decision_body(body_text) else {
        return rejected(ApprovalRejection::BodyRejected, Vec::new());
    };
    let Some(key) = context.board.first_pending_of(session_id) else {
        return match context.board.last_decided_of(session_id) {
            Some((k, g)) => rejected(ApprovalRejection::AlreadyDecided, decided_events(&k, g)),
            None => rejected(ApprovalRejection::NotFound, Vec::new()),
        };
    };
    let note = parse_decision_note(body_text);
    let info = context.board.entry_info(&key);
    match context
        .board
        .decide_with_note(&key, approval_of(request), note.clone())
    {
        Ok(given) => {
            record_allow_decision(request, info, note);
            allowed(vec![decided_event(&key, given)])
        }
        Err(DecideError::AlreadyDecided(given)) => rejected(
            ApprovalRejection::AlreadyDecided,
            decided_events(&key, given),
        ),
        Err(DecideError::NotFound) => rejected(ApprovalRejection::NotFound, Vec::new()),
    }
}
