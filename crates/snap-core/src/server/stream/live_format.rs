//! 실시간 세션 이벤트를 SSE 서식 이벤트로 바꾸는 포맷터.
//! `after` 번호를 싣고, 이벤트 이름은 클라이언트 계약 그대로 씀.

use crate::server::stream::live_contract::AFTER_FIELD;
use crate::server::stream::live_contract::LiveEvent;
use crate::server::stream::live_contract::name_of;
use crate::server::stream::types::FormattedEvent;
use serde_json::json;

/// 세션 이벤트 목록을 서식 이벤트 목록으로 바꿈. `after`는 목록 앞 번호(`first_after`)부터 순서대로 증가.
#[must_use]
pub fn format_live_events(
    session_id: &str,
    first_after: u64,
    events: &[LiveEvent],
) -> Vec<FormattedEvent> {
    events
        .iter()
        .enumerate()
        .map(|(step, event)| format_one(session_id, event, first_after + step as u64))
        .collect()
}

/// 세션 이벤트 하나를 서식 이벤트로 바꿈.
fn format_one(session_id: &str, event: &LiveEvent, after: u64) -> FormattedEvent {
    FormattedEvent {
        event: name_of(event),
        id: after,
        data: payload(session_id, event, after),
    }
}

/// 서식 이벤트 `data` 내용. 세션 ID·`after` 번호·이벤트 칸을 json으로 담음.
fn payload(session_id: &str, event: &LiveEvent, after: u64) -> String {
    let body = match event {
        LiveEvent::UserMessage {
            text,
            client_id,
            attachment_count,
        } => json!({
            "text": text,
            "client_id": client_id,
            "attachment_count": attachment_count,
        }),
        LiveEvent::ReasoningText { text } => json!({ "text": text }),
        LiveEvent::AssistantText { text } => json!({ "text": text }),
        LiveEvent::ToolCall { name } => {
            json!({ "name": name, "tool_name": name, "status": "loading" })
        }
        LiveEvent::ToolResult { name } => {
            json!({ "name": name, "tool_name": name, "status": "completed", "result": name })
        }
        LiveEvent::ToolCallDetailed {
            call_id,
            name,
            target,
        } => json!({
            "call_id": call_id,
            "name": name,
            "tool_name": name,
            "target": target,
            "status": "loading",
        }),
        LiveEvent::ToolResultDetailed {
            call_id,
            name,
            target,
            is_error,
            duration_ms,
            result,
            diff,
        } => json!({
            "call_id": call_id,
            "name": name,
            "tool_name": name,
            "target": target,
            "is_error": is_error,
            "duration_ms": duration_ms,
            "status": if *is_error { "error" } else { "completed" },
            "result": result,
            "diff": diff,
        }),
        LiveEvent::ApprovalRequest { key, description } => {
            json!({ "key": key, "description": description })
        }
        LiveEvent::ApprovalDecision { key, approved } => {
            json!({ "key": key, "state": "decided", "approved": approved })
        }
        LiveEvent::TurnInterrupted => json!({ "interrupted": true }),
        LiveEvent::MessageQueued => json!({ "queued": true }),
        LiveEvent::MessageRejected { reason } => json!({ "queued": false, "reason": reason }),
        LiveEvent::MonitorDetected { category, rule } => {
            json!({ "category": category, "rule": rule })
        }
        LiveEvent::CompactNotice {
            summary_applied,
            before_turns,
            after_turns,
            notices,
        } => json!({
            "summary_applied": summary_applied,
            "before_turns": before_turns,
            "after_turns": after_turns,
            "notices": notices,
        }),
        LiveEvent::SessionEnd => json!({}),
    };
    let mut content = serde_json::Map::new();
    content.insert(AFTER_FIELD.to_owned(), json!(after));
    content.insert(
        crate::consts::server::LIVE_EVENT_SESSION_FIELD.to_owned(),
        json!(session_id),
    );
    if let serde_json::Value::Object(fields) = body {
        content.extend(fields);
    }
    serde_json::to_string(&content).unwrap_or_default()
}
