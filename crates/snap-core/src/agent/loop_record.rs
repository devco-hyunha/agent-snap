//! 루프 왕복용 기록 쌓기와 상한 판별.

use crate::agent::record::MessageRecord;
use crate::agent::request::LoopRequest;
use crate::agent::step_watch::watch_tool_step_in_context;
use crate::agent::tool::run_call;
use crate::agent::types::RecordedToolCall;
use crate::llm::Delta;
use crate::tools::ExecuteScript;
use crate::tools::ToolContext;
use crate::tools::ToolMoment;
use crate::tools::ToolNoticeDetail;
use crate::tools::ToolRegistry;
use crate::tools::extract_tool_target;
use crate::tools::summarize_tool_result;

/// 규범·AGENTS.md·과제를 순서대로 쌓은 기록을 만듦.
/// AGENTS.md 읽기 표시가 있으면 같은 기록에 함께 남김.
pub fn start_record(request: &LoopRequest) -> MessageRecord {
    let mut record = MessageRecord::new();
    record.start_with_history(
        &request.norms,
        request.project_rules.as_deref(),
        &request.prior_turns,
        &request.task,
        request.attachments.clone(),
    );
    if let Some(notice) = &request.project_rules_notice {
        record.append_system_notice(notice);
    }
    if let Some(supplement) = &request.context_supplement {
        record.append_system_notice(supplement);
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

/// 도구가 쌓은 `execute` 호출 기록을 요청 기록용 한 줄로 만듦. `execute` 외 도구는 없음.
fn execute_record_line(registry: &ToolRegistry, name: &str) -> Option<String> {
    let execute = registry
        .find(name)?
        .as_any()
        .downcast_ref::<ExecuteScript>()?;
    let lines = execute.call_lines();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// 자동 모드면 스텝 감지를 교정 배선 감시체로 감싸 감지 → 교정 루프 → 재요청을 이음.
/// 컨텍스트의 감시-교정 상태 칸을 읽어 자동 모드 교정 루프에 이어 붙임.
pub async fn record_tool_results(
    record: &mut MessageRecord,
    calls: &[RecordedToolCall],
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    is_text: bool,
) {
    for call in calls {
        watch_tool_step_in_context(context, call);
        // 도구를 쓰기 직전과 실행이 끝난 직후를 알림 채널로 알림(구독자가 없으면 아무것도 하지 않음).
        let target = extract_tool_target(&call.arguments);
        let call_id = call.id.clone().unwrap_or_default();
        let before_detail = ToolNoticeDetail {
            call_id: call_id.clone(),
            name: call.name.clone(),
            target: target.clone(),
            is_error: false,
            duration_ms: 0,
            result: String::new(),
            diff: None,
        };
        context.tool_notice().notify(ToolMoment::Before, &call.name);
        context
            .tool_notice()
            .notify_detail(ToolMoment::Before, &before_detail);
        let started = std::time::Instant::now();
        let content = run_call(call, registry, context).await;
        let duration_ms = started.elapsed().as_millis() as u64;
        let is_error = content.starts_with(crate::locale::tools::TOOL_FAILURE_PREFIX.as_str())
            || content.contains(crate::locale::agent::TOOL_APPROVAL_REJECTED.as_str());
        let diff = extract_inline_diff(&content);
        let after_detail = ToolNoticeDetail {
            call_id,
            name: call.name.clone(),
            target,
            is_error,
            duration_ms,
            result: summarize_tool_result(&content),
            diff,
        };
        context.tool_notice().notify(ToolMoment::After, &call.name);
        context
            .tool_notice()
            .notify_detail(ToolMoment::After, &after_detail);
        let execute_line = execute_record_line(registry, &call.name);
        if is_text {
            record.push_text_tool_result(&content);
            if let Some(line) = execute_line {
                record.push_text_tool_result(&line);
            }
            continue;
        }
        record.push_tool_result(call, &content);
        if let Some(line) = execute_line {
            record.push_text_tool_result(&line);
        }
    }
}

/// 도구 결과 본문에 포함된 ```` ```diff ... ``` ```` 코드 블록을 추출.
fn extract_inline_diff(content: &str) -> Option<String> {
    let start = content.find("```diff\n")?;
    let body = &content[start + "```diff\n".len()..];
    let end = body.find("\n```")?;
    let diff = body[..end].trim();
    (!diff.is_empty()).then(|| diff.to_owned())
}
