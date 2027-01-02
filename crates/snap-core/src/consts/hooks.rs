//! 훅 상수. 이벤트 이름·설정 선언 블록 표식·인자 키를 한곳에 모음.

/// 도구 호출 실행 전 훅 이벤트 이름.
pub const HOOK_EVENT_PRE_TOOL_USE: &str = "PreToolUse";

/// 도구 호출 실행 후 훅 이벤트 이름.
pub const HOOK_EVENT_POST_TOOL_USE: &str = "PostToolUse";

/// 세션 시작 훅 이벤트 이름.
pub const HOOK_EVENT_SESSION_START: &str = "SessionStart";

/// 사용자 프롬프트 제출 훅 이벤트 이름.
pub const HOOK_EVENT_USER_PROMPT_SUBMIT: &str = "UserPromptSubmit";

/// 턴 종료(중지) 훅 이벤트 이름.
pub const HOOK_EVENT_STOP: &str = "Stop";

/// 세션 종료 훅 이벤트 이름.
pub const HOOK_EVENT_SESSION_END: &str = "SessionEnd";

/// AGENTS.md 안 훅 설정 선언 시작 표식.
pub const HOOKS_BLOCK_BEGIN: &str = "<!-- snap-hooks:begin -->";

/// AGENTS.md 안 훅 설정 선언 끝 표식.
pub const HOOKS_BLOCK_END: &str = "<!-- snap-hooks:end -->";

/// 훅 스크립트 인자 키: 이벤트 이름.
pub const HOOK_INPUT_EVENT: &str = "event";

/// 훅 스크립트 인자 키: 대상 도구 이름.
pub const HOOK_INPUT_TOOL: &str = "tool";

/// 훅 스크립트 인자 키: 대상 도구 인자 값.
pub const HOOK_INPUT_INPUTS: &str = "inputs";

/// 훅 스크립트 인자 키: 재시도 사슬로 실행 중인지 플래그.
pub const HOOK_INPUT_RETRY_CHAIN_ACTIVE: &str = "retry_chain_active";

/// 훅 스크립트 인자 키: 이 실행에 붙은 승인 판정 사유 한 줄.
pub const HOOK_INPUT_APPROVAL_REASON: &str = "approval_reason";

/// 훅 스크립트 결과 판정: 결과 본문이 이 표식 문자열로 끝날 때만 거부로 봄.
pub const HOOK_RESULT_DENY_MARK: &str = "deny";

/// 훅 스크립트 실행 시간 상한 기본값 초. 기본 60초(외부 CLI 훅 관행과 맞춘 값).
pub const HOOK_TIMEOUT_SECONDS: u64 = 60;

/// 훅 스크립트 메모리 상한 바이트 32MiB. `execute` 스크립트(128MiB)보다 작게.
pub const HOOK_MEMORY_LIMIT_BYTES: usize = 32 * 1024 * 1024;

/// 훅 스크립트 스택 상한 바이트 128x1024. `execute` 스크립트(256x1024)보다 작게.
pub const HOOK_STACK_LIMIT_BYTES: usize = 128 * 1024;
