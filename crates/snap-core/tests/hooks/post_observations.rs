//! 후훅 관측 시험. 후훅 거부·타임아웃이 결과에 한 줄로 남는지 확인(소실 금지).

use snap_core::agent::RecordedToolCall;
use snap_core::agent::run_call;
use snap_core::consts::hooks::HOOK_EVENT_POST_TOOL_USE;
use snap_core::locale::hooks::HOOK_RESULT_REJECTED;

use crate::materials::AlwaysApproveAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_with_async;
use crate::materials::registry_with_tool;
use crate::materials::rules_text_with_hooks;

/// 후훅이 `deny` 표식으로 답하면 도구 결과는 유지되되 거부 한 줄이 함께 남음.
#[tokio::test]
async fn post_hook_deny_appends_record_line() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(&workspace, &config, &approver);
    workspace.write_rules(&rules_text_with_hooks(
        HOOK_EVENT_POST_TOOL_USE,
        &[r#""deny""#],
    ));
    let registry = registry_with_tool("echo_thing", false, "tool-mark");

    let text = run_call(&call("echo_thing"), &registry, &context).await;

    assert!(
        text.contains("tool-mark"),
        "post hook does not roll back the result: {text}"
    );
    assert!(
        text.contains(HOOK_RESULT_REJECTED.as_str()),
        "post hook denial is recorded on the result: {text}"
    );
}

/// 부분 일치는 오탐 아님. 표식 단어끼리 섞인 문장은 통과로 봄.
#[tokio::test]
async fn partial_deny_mark_text_passes() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(&workspace, &config, &approver);
    workspace.write_rules(&rules_text_with_hooks(
        HOOK_EVENT_POST_TOOL_USE,
        &[r#""not denied yet""#],
    ));
    let registry = registry_with_tool("echo_thing", false, "tool-mark");

    let text = run_call(&call("echo_thing"), &registry, &context).await;

    assert!(text.contains("tool-mark"), "tool result survives: {text}");
    assert!(
        !text.contains(HOOK_RESULT_REJECTED.as_str()),
        "text merely containing the mark does not deny: {text}"
    );
}

/// 도구 호출 하나. 인자는 빈 객체.
fn call(name: &str) -> RecordedToolCall {
    RecordedToolCall::new(None, name, "{}")
}
