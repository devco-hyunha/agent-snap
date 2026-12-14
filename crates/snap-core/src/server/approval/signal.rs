//! 승인 대기 통보 신호를 SSE 서식 이벤트로 바꾸는 포맷터.
//! 이벤트 이름은 대기 통보·결정 통보로 나누고, T4 SSE 이벤트 형식을 그대로 재사용함.

use crate::consts::server::APPROVAL_STATE_DECIDED;
use crate::consts::server::APPROVAL_STATE_PENDING;
use crate::consts::server::STREAM_EVENT_APPROVAL;
use crate::consts::server::STREAM_EVENT_DECISION;
use crate::server::approval::types::ApprovalSignal;
use crate::server::stream::types::FormattedEvent;
use crate::tools::Approval;

/// 승인 대기 통보 신호 목록을 서식 이벤트 목록으로 바꿈. `id`는 순서대로 1부터 증가.
#[must_use]
pub fn format_signals(signals: Vec<ApprovalSignal>, start_index: u64) -> Vec<FormattedEvent> {
    let mut events = Vec::new();
    for (index, signal) in (start_index..).zip(signals) {
        match signal {
            ApprovalSignal::Waiting { key, description } => events.push(FormattedEvent {
                event: STREAM_EVENT_APPROVAL,
                id: index,
                data: payload(&key, &description, APPROVAL_STATE_PENDING),
            }),
            ApprovalSignal::Decided { key, approval } => events.push(FormattedEvent {
                event: STREAM_EVENT_DECISION,
                id: index,
                data: decided_payload(&key, approval),
            }),
        }
    }
    events
}

/// 대기 통보 이벤트 `data` 내용. 열쇠·설명·상태를 json으로 담음.
fn payload(key: &str, description: &str, state: &str) -> String {
    let content = serde_json::json!({
        "key": key,
        "description": description,
        "state": state,
    });
    serde_json::to_string(&content).unwrap_or_default()
}

/// 결정 통보 이벤트 `data` 내용. 열쇠·확정 승인 결과를 json으로 담음.
fn decided_payload(key: &str, approval: Approval) -> String {
    let content = serde_json::json!({
        "key": key,
        "state": APPROVAL_STATE_DECIDED,
        "approved": approval.is_allowed(),
    });
    serde_json::to_string(&content).unwrap_or_default()
}
