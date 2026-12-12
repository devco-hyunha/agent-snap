//! execute 브리지 상수. 스크립트 실행 한도와 호출 기록 형식 값만 둠.

/// 스크립트 메모리 상한 바이트 128MiB.
pub const SCRIPT_MEMORY_LIMIT_BYTES: usize = 128 * 1024 * 1024;

/// 스크립트 스택 상한 바이트 256x1024.
pub const SCRIPT_MAX_STACK_BYTES: usize = 256 * 1024;

/// 호출 기록 접두 `[execute][i/total]` 첫 칸.
pub const EXECUTE_CALL_PREFIX: &str = "[execute]";

/// 호출 기록 접두 두 번째 칸 형식. 순번과 총호출 수를 붙임.
pub const EXECUTE_CALL_TOTAL_MARK: &str = "/";

/// 호출 기록 요약 상한 글자 수 200자.
pub const EXECUTE_SUMMARY_MAX_CHARS: usize = 200;
