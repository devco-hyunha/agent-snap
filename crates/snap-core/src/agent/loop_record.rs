//! 루프 왕복이 쓰는 기록·상한 검사 헬퍼 자리. 기록 쌓기와 상한 판별만 담음.

use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::agent::tool_run::run_call;
use crate::agent::types::RecordedToolCall;
use crate::llm::Delta;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;

/// 규범·AGENTS.md 원문·과제를 순서대로 쌓은 기록을 만듦.
pub fn start_record(request: &LoopRequest) -> MessageRecord {
    let mut record = MessageRecord::new();
    record.start(
        &request.norms,
        request.project_rules.as_deref(),
        &request.task,
    );
    record
}

/// 도구 라운드가 상한만큼 돌았는지 판별함.
pub const fn at_round_limit(request: &LoopRequest, rounds: u32) -> bool {
    rounds >= request.limits.max_tool_rounds
}

/// 어시스턴트 응답을 기록에 쌓고, 기록용 도구 호출 목록을 돌려줌.
pub fn record_assistant(record: &mut MessageRecord, delta: &Delta) -> Vec<RecordedToolCall> {
    let calls: Vec<RecordedToolCall> = delta
        .tool_calls
        .iter()
        .map(RecordedToolCall::from)
        .collect();
    record.push_assistant(&delta.content, &calls);
    calls
}

/// 도구 호출마다 실행한 결과를 기록에 쌓음.
pub fn record_tool_results(
    record: &mut MessageRecord,
    calls: &[RecordedToolCall],
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
) {
    for call in calls {
        let content = run_call(call, registry, context);
        record.push_tool_result(call, &content);
    }
}
