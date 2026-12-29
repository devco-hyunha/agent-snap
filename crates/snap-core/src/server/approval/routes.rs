//! 승인 요청 라우트 진입. `POST` 결정 요청을 받아 가드를 거친 뒤 대기 목록에 결정을 정함.
//! 확인 순서: 토큰 인증 → 본문 해석 → 열쇠 확인 → 결정 확정 → 대기 통보 변환. 리스너 점화·Axum 배선은 범위 밖.

use crate::server::approval::board::DecideError;
use crate::server::approval::body::parse_decision_body;
use crate::server::approval::rejection::status_of;
use crate::server::approval::signal::format_signals;
use crate::server::approval::types::ApprovalContext;
use crate::server::approval::types::ApprovalOutcome;
use crate::server::approval::types::ApprovalRejection;
use crate::server::approval::types::ApprovalSignal;
use crate::server::approval::types::DecisionRequest;
use crate::server::approval::types::ReplyContext;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::stream::types::FormattedEvent;
use crate::tools::Approval;

/// 결정 라우트. 토큰 인증 뒤 본문을 해석하고 열쇠에 맞는 대기 건에 결정을 정함.
#[must_use]
pub fn decision_route(
    context: &ApprovalContext,
    header_value: Option<&str>,
    key: &str,
    body_text: &str,
) -> ApprovalOutcome {
    if check_token(header_value, &context.token).is_err() {
        // 토큰 가드는 인증 거부만 주므로 승인 쪽 거부 하나로 옮긴다.
        return rejected(ApprovalRejection::AuthRejected, Vec::new());
    }
    let request = match parse_decision_body(body_text) {
        Ok(request) => request,
        Err(_) => return rejected(ApprovalRejection::BodyRejected, Vec::new()),
    };
    let approval = match request {
        DecisionRequest::Allow | DecisionRequest::AllowSession | DecisionRequest::AllowPattern => {
            Approval::Approved
        }
        DecisionRequest::Deny => Approval::Rejected,
    };
    match context.board.decide(key, approval) {
        Ok(given) => allowed(vec![decided_event(key, given)]),
        Err(DecideError::AlreadyDecided(given)) => rejected(
            ApprovalRejection::AlreadyDecided,
            decided_events(key, given),
        ),
        Err(DecideError::NotFound) => rejected(ApprovalRejection::NotFound, Vec::new()),
    }
}

/// 대기 중 승인 요청 목록을 통보 이벤트로 바꿈. 현재 대기 목록 전체를 싣음.
#[must_use]
pub fn waiting_route(context: &ApprovalContext, header_value: Option<&str>) -> ApprovalOutcome {
    if check_token(header_value, &context.token).is_err() {
        // 토큰 가드는 인증 거부만 주므로 승인 쪽 거부 하나로 옮긴다.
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

/// 세션 단위 승인 회신 라우트. 토큰 인증·접근 범위 뒤 그 세션의 대기 중 건에 결정을 정함.
/// 열쇠 없이 보내도 그 세션의 대기 중 첫 건에 결정을 정한다(세션 단위 회신 형식).
/// 다른 세션의 건은 고르지 않으며, 그 세션에 대기 건이 없으면 `NotFound`로 거부한다.
/// 가드 거부는 세션 라우트 구분을 그대로 실음(인증 401·범위 403·세션 없음 404).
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
    let request = match parse_decision_body(body_text) {
        Ok(request) => request,
        Err(_) => return rejected(ApprovalRejection::BodyRejected, Vec::new()),
    };
    let approval = match request {
        DecisionRequest::Allow | DecisionRequest::AllowSession | DecisionRequest::AllowPattern => {
            Approval::Approved
        }
        DecisionRequest::Deny => Approval::Rejected,
    };
    // 그 세션에 걸린 대기 중 건만 고름. 다른 세션의 건이 결정되는 일이 없게 함.
    // 그 세션에 대기 중 건이 없으면 그 세션의 마지막 결정 결과를 알려 주고, 아무것도 없으면 없음을 알림.
    let Some(key) = context.board.first_pending_of(session_id) else {
        return match context.board.last_decided_of(session_id) {
            Some((key, given)) => rejected(
                ApprovalRejection::AlreadyDecided,
                decided_events(&key, given),
            ),
            None => rejected(ApprovalRejection::NotFound, Vec::new()),
        };
    };
    match context.board.decide(&key, approval) {
        Ok(given) => allowed(vec![decided_event(&key, given)]),
        Err(DecideError::AlreadyDecided(given)) => rejected(
            ApprovalRejection::AlreadyDecided,
            decided_events(&key, given),
        ),
        Err(DecideError::NotFound) => rejected(ApprovalRejection::NotFound, Vec::new()),
    }
}

/// 세션 라우트 가드 거부를 승인 쪽 거부로 옮김. 세션 구분이 그대로 살도록 구분마다 대응.
const fn session_rejection_of(rejection: Rejection) -> ApprovalRejection {
    match rejection {
        Rejection::AuthRejected => ApprovalRejection::AuthRejected,
        Rejection::ScopeRejected => ApprovalRejection::ScopeRejected,
        Rejection::NotFound => ApprovalRejection::NotFound,
        _ => ApprovalRejection::NotFound,
    }
}

/// 통과 결과. 서식 이벤트 목록을 붙여 돌려줌.
fn allowed(events: Vec<FormattedEvent>) -> ApprovalOutcome {
    ApprovalOutcome {
        status: 200,
        rejection: None,
        events,
    }
}

/// 거부 결과. 거부 구분별 상태 코드를 붙임.
fn rejected(rejection: ApprovalRejection, events: Vec<FormattedEvent>) -> ApprovalOutcome {
    ApprovalOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
        events,
    }
}

/// 결정 통보 이벤트 하나.
fn decided_event(key: &str, approval: Approval) -> FormattedEvent {
    format_signals(vec![decided_signal(key, approval)], 1)
        .into_iter()
        .next()
        .unwrap_or_else(fallback_event)
}

/// 결정 통보 이벤트 목록. 이미 결정된 요청에 대한 알림.
fn decided_events(key: &str, approval: Approval) -> Vec<FormattedEvent> {
    format_signals(vec![decided_signal(key, approval)], 1)
}

/// 결정 통보 신호 하나.
fn decided_signal(key: &str, approval: Approval) -> ApprovalSignal {
    ApprovalSignal::Decided {
        key: key.to_owned(),
        approval,
    }
}

/// 이벤트가 안 나왔을 때의 빈 결정 이벤트. 서식 함수는 항상 하나를 내므로 여기 도달하지 않음.
fn fallback_event() -> FormattedEvent {
    FormattedEvent {
        event: crate::consts::server::STREAM_EVENT_DECISION,
        id: 1,
        data: String::new(),
    }
}

/// 대기 통보 이벤트 목록으로 통과 결과를 만듦.
fn allowed_with_events(signals: Vec<ApprovalSignal>) -> ApprovalOutcome {
    ApprovalOutcome {
        status: 200,
        rejection: None,
        events: format_signals(signals, 1),
    }
}
