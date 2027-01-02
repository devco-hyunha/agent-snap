//! 에이전트가 `write_file`·`edit_file`로 작성한 본문을 감시 규칙으로 자동 검사.

use crate::llm::ChunkDelta;
use crate::llm::FieldText;
use crate::monitor::Detection;
use crate::monitor::Monitor;
use crate::monitor::MonitorEvent;
use crate::monitor::chunk_monitor_set;
use crate::tools::ToolContext;

/// 작성·편집된 텍스트 본문을 언어 혼동·반복 감시기에 통과시켜 위반 시 경고 한 줄 반환.
#[must_use]
pub(crate) fn watch_written_document(context: &ToolContext<'_>, text: &str) -> Option<String> {
    let settings = &context.config.monitor;
    if !settings.monitoring_active() || text.trim().is_empty() {
        return None;
    }
    let mut set = chunk_monitor_set(&settings.rules);
    let chunk = ChunkDelta {
        content: FieldText::Text(text.to_owned()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        finish_reason: None,
        usage: None,
        unknown_fields: Default::default(),
    };
    let Detection::Found(hit) = set.on_chunk(&chunk) else {
        return None;
    };
    if let Some(state) = context.monitor_state() {
        let _ = state.events.record(MonitorEvent::Detection(&hit));
    }
    Some(format!("[문서 감시 경고: {}] {}", hit.rule, hit.evidence))
}
