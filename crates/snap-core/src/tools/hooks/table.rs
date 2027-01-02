//! 훅 이벤트→핸들러 매핑 표. 이벤트 이름으로 실행 함수를 고르는 한곳 정본.

use crate::consts::hooks::HOOK_EVENT_POST_TOOL_USE;
use crate::consts::hooks::HOOK_EVENT_PRE_TOOL_USE;
use crate::consts::hooks::HOOK_EVENT_SESSION_END;
use crate::consts::hooks::HOOK_EVENT_SESSION_START;
use crate::consts::hooks::HOOK_EVENT_STOP;
use crate::consts::hooks::HOOK_EVENT_USER_PROMPT_SUBMIT;

/// 이벤트 핸들러 표시(표식). 실행 본문은 `runner::run_event_hooks` 하나가 맡음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HookHandler {
    /// 도구 실행 직전(`PreToolUse`). 거부면 도구 실행도 함께 막음.
    PreToolUse,
    /// 도구 실행 직후(`PostToolUse`). 거부는 기록만 맡음.
    PostToolUse,
    /// 세션 시작(`SessionStart`).
    SessionStart,
    /// 사용자 프롬프트 제출(`UserPromptSubmit`).
    UserPromptSubmit,
    /// 턴 종료(`Stop`). 재시도 사슬 중 재귀 실행 차단 대상.
    Stop,
    /// 세션 종료(`SessionEnd`).
    SessionEnd,
}

/// 이벤트 이름으로 핸들러를 고름. 목록 밖 이벤트는 없음.
#[must_use]
pub(crate) fn handler_for(event: &str) -> Option<HookHandler> {
    match event {
        HOOK_EVENT_PRE_TOOL_USE => Some(HookHandler::PreToolUse),
        HOOK_EVENT_POST_TOOL_USE => Some(HookHandler::PostToolUse),
        HOOK_EVENT_SESSION_START => Some(HookHandler::SessionStart),
        HOOK_EVENT_USER_PROMPT_SUBMIT => Some(HookHandler::UserPromptSubmit),
        HOOK_EVENT_STOP => Some(HookHandler::Stop),
        HOOK_EVENT_SESSION_END => Some(HookHandler::SessionEnd),
        _ => None,
    }
}
