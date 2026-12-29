//! 승인 라우트 공통 헬퍼(결정 허용 캐시 기록·응답/이벤트 변환).

use crate::server::approval::body::is_safe_approval_pattern;
use crate::server::approval::rejection::status_of;
use crate::server::approval::session_allow::remember_deny_note;
use crate::server::approval::session_allow::remember_pattern_allow;
use crate::server::approval::session_allow::remember_session_allow;
use crate::server::approval::signal::format_signals;
use crate::server::approval::types::ApprovalOutcome;
use crate::server::approval::types::ApprovalRejection;
use crate::server::approval::types::ApprovalSignal;
use crate::server::approval::types::DecisionRequest;
use crate::server::session::rejection::Rejection;
use crate::server::stream::types::FormattedEvent;
use crate::tools::Approval;

/// `AllowSession`·`AllowPattern`·`Deny(note)` 결정을 캐시/영속 저장소에 기록.
pub(super) fn record_allow_decision(
    request: DecisionRequest,
    info: Option<(String, String)>,
    note: Option<String>,
) {
    let Some((sid, desc)) = info else { return };
    match request {
        DecisionRequest::AllowSession => remember_session_allow(&sid, &desc),
        DecisionRequest::AllowPattern => {
            remember_session_allow(&sid, &desc);
            if is_safe_approval_pattern(&desc) {
                remember_pattern_allow(&desc);
            }
        }
        DecisionRequest::Deny => {
            if let Some(feedback) = note {
                remember_deny_note(&desc, &feedback);
            }
        }
        DecisionRequest::Allow => {}
    }
}

/// 결정 요청을 코어 승인 값으로 변환.
pub(super) const fn approval_of(request: DecisionRequest) -> Approval {
    match request {
        DecisionRequest::Allow | DecisionRequest::AllowSession | DecisionRequest::AllowPattern => {
            Approval::Approved
        }
        DecisionRequest::Deny => Approval::Rejected,
    }
}

/// 세션 라우트 가드 거부를 승인 쪽 거부로 옮김.
pub(super) const fn session_rejection_of(rejection: Rejection) -> ApprovalRejection {
    match rejection {
        Rejection::AuthRejected => ApprovalRejection::AuthRejected,
        Rejection::ScopeRejected => ApprovalRejection::ScopeRejected,
        _ => ApprovalRejection::NotFound,
    }
}

pub(super) fn allowed(events: Vec<FormattedEvent>) -> ApprovalOutcome {
    ApprovalOutcome {
        status: 200,
        rejection: None,
        events,
    }
}

pub(super) fn rejected(
    rejection: ApprovalRejection,
    events: Vec<FormattedEvent>,
) -> ApprovalOutcome {
    ApprovalOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
        events,
    }
}

pub(super) fn decided_event(key: &str, approval: Approval) -> FormattedEvent {
    decided_events(key, approval)
        .into_iter()
        .next()
        .unwrap_or_else(|| FormattedEvent {
            event: crate::consts::server::STREAM_EVENT_DECISION,
            id: 1,
            data: String::new(),
        })
}

pub(super) fn decided_events(key: &str, approval: Approval) -> Vec<FormattedEvent> {
    format_signals(
        vec![ApprovalSignal::Decided {
            key: key.to_owned(),
            approval,
        }],
        1,
    )
}

pub(super) fn allowed_with_events(signals: Vec<ApprovalSignal>) -> ApprovalOutcome {
    ApprovalOutcome {
        status: 200,
        rejection: None,
        events: format_signals(signals, 1),
    }
}
