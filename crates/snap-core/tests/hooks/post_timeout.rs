//! 후훅 타임아웃 관측 시험. 후훅 타임아웃이 결과에 소실되지 않고 경고 한 줄로 남는지 확인.

use snap_core::agent::RecordedToolCall;
use snap_core::agent::run_call;
use snap_core::consts::hooks::HOOK_EVENT_POST_TOOL_USE;
use snap_core::locale::hooks::HOOK_POST_TIMEOUT_LOST;

use crate::materials::AlwaysApproveAsync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::context_with_async;
use crate::materials::registry_with_tool;
use crate::materials::rules_text_with_script;

/// 후훅이 시간 상한을 넘기면 결과에 소실 경고 한 줄이 남음(`let _` 소실 금지 확인).
#[tokio::test]
async fn post_hook_timeout_leaves_warning_line() {
    let workspace = Workspace::new();
    let config = config();
    let approver = AlwaysApproveAsync;
    let context = context_with_async(&workspace, &config, &approver);
    // 시간 상한 1초, 스크립트는 무한 루프. 후훅만 타임아웃이 나야 함.
    workspace.write_rules(&rules_text_with_script(
        HOOK_EVENT_POST_TOOL_USE,
        "var n = 0; while (true) { n = n + 1; } \"done\";",
        1,
    ));
    let registry = registry_with_tool("echo_thing", false, "tool-mark");

    let text = run_call(&call("echo_thing"), &registry, &context).await;

    assert!(
        text.contains("tool-mark"),
        "post hook timeout does not roll back the result: {text}"
    );
    assert!(
        text.contains(HOOK_POST_TIMEOUT_LOST.as_str()),
        "post hook timeout leaves a warning line: {text}"
    );
}

/// 도구 호출 하나. 인자는 빈 객체.
fn call(name: &str) -> RecordedToolCall {
    RecordedToolCall::new(None, name, "{}")
}
