//! 한국어 `execute` 브리지 문구. 스크립트 결과와 한도 안내 한 줄 문구만 둠.

/// 허용 목록 밖 도구 호출 거부 문구.
pub const EXECUTE_TOOL_DENIED: &str = "허용되지 않은 도구 호출입니다";

/// 스크립트 인자 결손·빈 값 문구.
pub const EXECUTE_EMPTY_SCRIPT: &str = "스크립트 문자열이 없습니다";

/// 엔진 기동·등록 실패 문구.
pub const EXECUTE_ENGINE_FAILED: &str = "스크립트 엔진을 시작할 수 없습니다";

/// 메모리 상한 초과 문구.
pub const EXECUTE_MEMORY_EXCEEDED: &str = "메모리 상한을 넘겨 스크립트를 멈췄습니다";

/// 스택 상한 초과 문구.
pub const EXECUTE_STACK_EXCEEDED: &str = "스택 상한을 넘겨 스크립트를 멈췄습니다";

/// 시간 상한 초과 문구.
pub const EXECUTE_TIME_EXCEEDED: &str = "스크립트 실행 시간 상한을 넘겨 멈췄습니다";

/// 스크립트 구문 오류 문구.
pub const EXECUTE_SYNTAX_FAILED: &str = "스크립트 구문이 올바르지 않습니다";

/// 스크립트 최종 값 읽기 실패 문구.
pub const EXECUTE_VALUE_FAILED: &str = "스크립트 최종 값을 문자열로 바꿀 수 없습니다";

/// `execute` 스키마의 `script` 설명.
pub const EXECUTE_SCHEMA_SCRIPT: &str =
    "실행할 JavaScript 문자열. 도구 호출은 call(tool, 인자)로 합니다";
