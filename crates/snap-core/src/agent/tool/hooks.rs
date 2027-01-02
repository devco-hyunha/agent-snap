//! 도구 호출 경로 훅 지점 조립. 전훅·후훅 실행과 거부 판정.
//!
//! 지점은 승인 통과 뒤·실행 직전(전훅), 실행 직후(후훅).
//! 전훅 거부는 그 도구 호출만 거부, 루프는 계속.
//! 후훅 거부는 결과 되돌리기가 아니라 결과 본문 기록 한 줄(관측 수단).

use serde_json::Value;

use crate::consts::hooks::HOOK_EVENT_POST_TOOL_USE;
use crate::consts::hooks::HOOK_EVENT_PRE_TOOL_USE;
use crate::locale::hooks::HOOK_POST_TIMEOUT_LOST;
use crate::tools::HookDenialKind;
use crate::tools::HookOutcomeRecord;
use crate::tools::HookRun;
use crate::tools::HookRunContext;
use crate::tools::ToolContext;
use crate::tools::run_hooks_for;

/// 승인 통과 뒤·실행 직전 전훅(`PreToolUse`) 실행.
/// 거부면 그 도구 호출을 거부하는 한 줄 반환, 통과면 없음(실행 계속).
pub(crate) async fn pre_hook_body(
    name: &str,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> Option<String> {
    let records = run_hooks_for(
        HOOK_EVENT_PRE_TOOL_USE,
        &hook_context(context),
        name,
        arguments,
        context,
    )
    .await;
    records
        .into_iter()
        .find(|record| matches!(record.run, HookRun::Denied { .. }))
        .map(|record| denial_line(record.run))
}

/// 실행 직후 후훅(`PostToolUse`) 실행.
/// 거부·타임아웃은 결과 되돌리기가 아니라 결과에 붙일 한 줄 목록.
pub(crate) async fn post_hook_body(
    name: &str,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> Vec<String> {
    let records = run_hooks_for(
        HOOK_EVENT_POST_TOOL_USE,
        &hook_context(context),
        name,
        arguments,
        context,
    )
    .await;
    record_lines(&records)
}

/// 생애주기 이벤트 훅(`SessionStart`·`UserPromptSubmit`·`Stop`·`SessionEnd`) 실행.
pub(crate) async fn run_lifecycle_hooks(
    event: &str,
    payload: &Value,
    context: &ToolContext<'_>,
) -> Vec<String> {
    let records = run_hooks_for(event, &hook_context(context), event, payload, context).await;
    record_lines(&records)
}

/// 훅 실행 컨텍스트 하나를 매 호출마다 생성. 선언 없으면 빈 목록으로 통과.
fn hook_context(context: &ToolContext<'_>) -> HookRunContext {
    HookRunContext::from_rules(context)
}

/// 후훅 결과 기록을 관측 한 줄 목록으로 변환. 거부 종류로 타임아웃을 가리고 나머지는 사유.
fn record_lines(records: &[HookOutcomeRecord]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for record in records {
        match &record.run {
            HookRun::Denied { reason, kind } => match kind {
                HookDenialKind::Timeout => lines.push(HOOK_POST_TIMEOUT_LOST.to_owned()),
                _ => lines.push(reason.clone()),
            },
            HookRun::Passed { .. } => {}
        }
    }
    lines
}

/// 거부 결과를 모델에 돌려줄 한 줄. 이벤트 문구는 사유에 이미 섞여 옴(`gate`에서 조립).
fn denial_line(run: HookRun) -> String {
    match run {
        HookRun::Denied { reason, .. } => reason,
        HookRun::Passed { summary } => summary,
    }
}
