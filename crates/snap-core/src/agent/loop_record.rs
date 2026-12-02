//! 루프 왕복용 기록 쌓기와 상한 판별.

use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::agent::tool::run_call;
use crate::agent::types::RecordedToolCall;
use crate::llm::Delta;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;

/// 규범·AGENTS.md·과제를 순서대로 쌓은 기록을 만듦.
/// AGENTS.md 읽기 표시가 있으면 같은 기록에 함께 남김.
pub fn start_record(request: &LoopRequest) -> MessageRecord {
    let mut record = MessageRecord::new();
    record.start(
        &request.norms,
        request.project_rules.as_deref(),
        &request.task,
    );
    if let Some(notice) = &request.project_rules_notice {
        record.append_system_notice(notice);
    }
    record
}

/// 도구 라운드가 상한에 닿았는지 판별함.
pub const fn at_round_limit(request: &LoopRequest, rounds: u32) -> bool {
    rounds >= request.limits.max_tool_rounds
}

/// 어시스턴트 응답을 쌓고 기록용 도구 호출 목록을 돌림.
pub fn record_assistant(record: &mut MessageRecord, delta: &Delta) -> Vec<RecordedToolCall> {
    let calls: Vec<RecordedToolCall> = delta
        .tool_calls
        .iter()
        .map(RecordedToolCall::from)
        .collect();
    record.push_assistant(&delta.content, &calls);
    calls
}

/// 글자 형식의 어시스턴트 줄을 호출 목록 없이 쌓음.
pub fn record_text_assistant(record: &mut MessageRecord, content: &str) {
    record.push_assistant(content, &[]);
}

/// 도구 호출마다 실행 결과를 기록에 쌓음.
/// `tools` 배열 형식은 `role: tool`, 글자 형식은 도구 결과를 `role: user` 글자로 붙임.
pub async fn record_tool_results(
    record: &mut MessageRecord,
    calls: &[RecordedToolCall],
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    is_text: bool,
) {
    for call in calls {
        let content = run_call(call, registry, context).await;
        if is_text {
            record.push_text_tool_result(&content);
            continue;
        }
        record.push_tool_result(call, &content);
    }
}
