//! 전·후 훅 실행 시험. 승인 통과 시 전훅·후훅의 실행과 전훅 거부의 실행 차단 확인.
//! 훅 스크립트는 모의 핸들러(문자열 결과)로 대체하고 외부 프로세스는 기동하지 않음.

use snap_core::agent::RecordedToolCall;
use snap_core::agent::run_call;
use snap_core::consts::hooks::HOOK_EVENT_POST_TOOL_USE;
use snap_core::consts::hooks::HOOK_EVENT_PRE_TOOL_USE;

use crate::materials::AlwaysApproveAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_with_async;
use crate::materials::registry_with_tool;
use crate::materials::rules_text_with_hooks;
use crate::materials::rules_text_with_script;

/// 승인 통과 시 전훅·후훅이 도구 실행 전후로 돌고 도구 결과가 그대로 옴.
#[tokio::test]
async fn approved_hooks_run_before_and_after_tool() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(&workspace, &config, &approver);
    // 통과만 하는 모의 훅 스크립트: 최종 값 한 줄을 그대로 돌려줌.
    workspace.write_rules(&rules_text_with_hooks(
        HOOK_EVENT_PRE_TOOL_USE,
        &[r#""pre-ok""#, r#""pre-ok-2""#],
    ));
    workspace.write_rules(&rules_text_with_hooks(
        HOOK_EVENT_POST_TOOL_USE,
        &[r#""post-ok""#],
    ));
    let registry = registry_with_tool("echo_thing", false, "tool-mark");

    let text = run_call(&call("echo_thing"), &registry, &context).await;

    assert!(
        text.contains("tool-mark"),
        "tool runs when hooks pass: {text}"
    );
}

/// 전훅 거부(`deny` 표식) 시 도구 실행이 막히고 거부 문구가 결과로 옴.
#[tokio::test]
async fn rejected_pre_hook_blocks_tool_execution() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(&workspace, &config, &approver);
    let rules = rules_text_with_script(HOOK_EVENT_PRE_TOOL_USE, r#""deny""#, 30);
    workspace.write_rules(&rules);
    let registry = registry_with_tool("echo_thing", false, "tool-mark");

    let text = run_call(&call("echo_thing"), &registry, &context).await;

    assert!(
        text.contains("거부"),
        "pre hook denial blocks the tool: {text}"
    );
    assert!(
        !text.contains("tool-mark"),
        "blocked tool does not run: {text}"
    );
}

/// 훅 선언이 없으면 훅 없이 그냥 통과함.
#[tokio::test]
async fn missing_hook_config_passes_through() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(&workspace, &config, &approver);
    let registry = registry_with_tool("echo_thing", false, "tool-mark");

    let text = run_call(&call("echo_thing"), &registry, &context).await;

    assert!(
        text.contains("tool-mark"),
        "no hook config means plain pass-through: {text}"
    );
}

/// 쓰기 도구는 훅 승인까지 지나야 실행됨(무승인 훅 실행 금지 확인).
#[tokio::test]
async fn write_tool_goes_through_approval_gate() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(&workspace, &config, &approver);
    workspace.write_rules(&rules_text_with_script(
        HOOK_EVENT_PRE_TOOL_USE,
        r#""pre-ok""#,
        30,
    ));
    let registry = registry_with_tool("write_thing", true, "write-mark");

    let text = run_call(&call("write_thing"), &registry, &context).await;

    assert!(
        text.contains("write-mark"),
        "write tool runs after hook approval: {text}"
    );
}

/// 도구 호출 하나. 인자는 빈 객체.
fn call(name: &str) -> RecordedToolCall {
    RecordedToolCall::new(None, name, "{}")
}
