//! 도구 승인과 훅 승인 표식 분리 시험.
//! 콘솔 도구 승인은 도구 쪽 표식만 소비하고, 훅 승인은 자기 표식을 따로 타야 통과.

use snap_core::agent::RecordedToolCall;
use snap_core::agent::run_call;
use snap_core::consts::hooks::HOOK_EVENT_PRE_TOOL_USE;

use crate::materials::AlwaysRejectAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_with_async;
use crate::materials::registry_with_tool;
use crate::materials::rules_text_with_hooks;

/// 쓰기 도구가 콘솔 승인을 받아도, 훅 승인 표식이 없으면 훅은 거부됨(표식 분리 확인).
#[tokio::test]
async fn tool_approval_does_not_leak_into_hook_approval() {
    let workspace = Workspace::new();
    let config = config();
    // 도구는 규칙상 승인이 필요 없지만 훅 판정은 항상 거부로 답하는 승인자를 씀.
    let approver = AlwaysRejectAsync;
    let context = context_with_async(&workspace, &config, &approver);
    context.set_approval_mark();
    workspace.write_rules(&rules_text_with_hooks(
        HOOK_EVENT_PRE_TOOL_USE,
        &[r#""pre-ok""#],
    ));
    let registry = registry_with_tool("write_thing", true, "write-mark");

    let text = run_call(&call("write_thing"), &registry, &context).await;

    assert!(
        text.contains("거부"),
        "hook approval needs its own gate, not the tool mark: {text}"
    );
    assert!(
        !text.contains("write-mark"),
        "tool does not run when the hook gate rejects: {text}"
    );
}

/// 콘솔 훅 승인 표식이 있으면 도구가 승인자를 안 타도 훅이 통과(훅 표식 소비 확인).
#[tokio::test]
async fn hook_mark_approves_hooks_without_tool_approver_reply() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysRejectAsync;
    let context = context_with_async(&workspace, &config, &approver);
    context.set_approval_mark();
    context.set_hook_approval_mark();
    workspace.write_rules(&rules_text_with_hooks(
        HOOK_EVENT_PRE_TOOL_USE,
        &[r#""pre-ok""#],
    ));
    let registry = registry_with_tool("write_thing", true, "write-mark");

    let text = run_call(&call("write_thing"), &registry, &context).await;

    assert!(
        text.contains("write-mark"),
        "hook mark approves the hook run: {text}"
    );
}

/// 도구 호출 하나. 인자는 빈 객체.
fn call(name: &str) -> RecordedToolCall {
    RecordedToolCall::new(None, name, "{}")
}
