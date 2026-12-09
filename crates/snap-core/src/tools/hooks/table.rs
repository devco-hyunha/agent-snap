//! 이벤트→핸들러 표. 이벤트 이름으로 실행 함수를 고르는 한곳 정본.

use crate::consts::hooks::HOOK_EVENT_POST_TOOL_USE;
use crate::consts::hooks::HOOK_EVENT_PRE_TOOL_USE;

/// 이벤트 핸들러 표시(표식). 실행 본문은 `runner::run_event_hooks` 하나가 맡고,
/// 표는 이벤트별 분기 자리만 제공(훅 이벤트 추가 때 이 표에서 고름).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HookHandler {
    /// 도구 실행 직전(`PreToolUse`). 거부면 도구 실행도 함께 막음.
    PreToolUse,

    /// 도구 실행 직후(`PostToolUse`). 거부는 기록만 맡음.
    PostToolUse,
}

/// 이벤트 이름으로 핸들러를 고름. 목록 밖 이벤트는 없음.
#[must_use]
pub(crate) fn handler_for(event: &str) -> Option<HookHandler> {
    match event {
        HOOK_EVENT_PRE_TOOL_USE => Some(HookHandler::PreToolUse),
        HOOK_EVENT_POST_TOOL_USE => Some(HookHandler::PostToolUse),
        _ => None,
    }
}
