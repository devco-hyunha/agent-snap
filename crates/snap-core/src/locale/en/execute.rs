//! 영어 `execute` 브리지 문구. 스크립트 결과와 한도 안내 한 줄 문구만 둠.

/// 허용 목록 밖 도구 호출 거부 문구.
pub const EXECUTE_TOOL_DENIED: &str = "This tool call is not allowed in the script";

/// 승인 게이트를 통과하지 못한 스크립트 안 호출 거부 문구. 도구 이름과 승인 사유를 뒤에 붙임.
pub const EXECUTE_APPROVAL_REJECTED: &str = "The script tool call was not approved";

/// 실행 창구용 스레드를 띄우지 못한 문구.
pub const EXECUTE_RUNNER_THREAD_FAILED: &str = "The runner worker thread failed to start";

/// 실행 창구 스레드의 결과를 회수하지 못한 문구.
pub const EXECUTE_RUNNER_REPLY_FAILED: &str = "The runner result could not be collected";

/// 승인할 도구를 등록 목록에서 찾지 못한 문구.
pub const EXECUTE_APPROVAL_TOOL_MISSING: &str = "The tool to approve is not in the registry";

/// 스크립트 인자 결손·빈 값 문구.
pub const EXECUTE_EMPTY_SCRIPT: &str = "The script string is missing";

/// 엔진 기동·등록 실패 문구.
pub const EXECUTE_ENGINE_FAILED: &str = "The script engine failed to start";

/// 메모리 상한 초과 문구.
pub const EXECUTE_MEMORY_EXCEEDED: &str = "The script stopped: memory limit exceeded";

/// 스택 상한 초과 문구.
pub const EXECUTE_STACK_EXCEEDED: &str = "The script stopped: stack limit exceeded";

/// 시간 상한 초과 문구.
pub const EXECUTE_TIME_EXCEEDED: &str = "The script stopped: time limit exceeded";

/// 스크립트 구문 오류 문구.
pub const EXECUTE_SYNTAX_FAILED: &str = "The script has a syntax error";

/// 스크립트 최종 값 읽기 실패 문구.
pub const EXECUTE_VALUE_FAILED: &str = "The script result is not a string";

/// `execute` 스키마의 `script` 설명.
pub const EXECUTE_SCHEMA_SCRIPT: &str =
    "JavaScript string to run. Call tools with call(tool, arguments)";
