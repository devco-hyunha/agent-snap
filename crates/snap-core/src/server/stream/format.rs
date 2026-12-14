//! 표시 신호를 SSE 표준 필드(`event:`·`id:`·`data:`) 서식으로 바꾸는 포맷터.
//! 이벤트 이름은 델타·종료·오류로 나누고, 델타는 02 델타 청크 원문을 그대로 싣음.

use crate::consts::server::STREAM_EVENT_DELTA;
use crate::consts::server::STREAM_EVENT_END;
use crate::consts::server::STREAM_EVENT_ERROR;
use crate::llm::Delta;
use crate::server::stream::types::FormattedEvent;
use crate::server::stream::types::Signal;

/// 표시 신호 목록을 서식 이벤트 목록으로 바꿈. `id`는 델타 순서대로 1부터 증가.
#[must_use]
pub fn format_signals(signals: Vec<Signal>, start_index: u64) -> Vec<FormattedEvent> {
    let mut index = start_index;
    let mut events = Vec::new();
    for signal in signals {
        match signal {
            Signal::Delta { payload } => {
                events.push(FormattedEvent {
                    event: STREAM_EVENT_DELTA,
                    id: index,
                    data: payload,
                });
                index += 1;
            }
            Signal::End {
                finish_reason,
                delta,
            } => events.push(FormattedEvent {
                event: STREAM_EVENT_END,
                id: index,
                data: end_payload(finish_reason, &delta),
            }),
            Signal::Error { error } => events.push(FormattedEvent {
                event: STREAM_EVENT_ERROR,
                id: index,
                data: error.to_string(),
            }),
        }
    }
    events
}

/// 종료 이벤트 `data` 내용. 종료 이유와 합친 델타 본문(문자열 칸)을 json으로 담음.
fn end_payload(finish_reason: Option<String>, delta: &Delta) -> String {
    let content = serde_json::json!({
        "finish_reason": finish_reason,
        "content": delta.content,
        "reasoning": delta.reasoning,
    });
    serde_json::to_string(&content).unwrap_or_default()
}
