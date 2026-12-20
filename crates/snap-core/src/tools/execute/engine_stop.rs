//! 엔진 실행 멈춤 사유 분류. 오류 글자를 한도 초과·구문 오류 사유 한 줄로 바꿈.

use crate::locale::execute::EXECUTE_MEMORY_EXCEEDED;
use crate::locale::execute::EXECUTE_STACK_EXCEEDED;
use crate::locale::execute::EXECUTE_SYNTAX_FAILED;
use crate::locale::execute::EXECUTE_VALUE_FAILED;

/// 엔진 오류 글자를 한도 초과·구문 오류 사유 한 줄로 바꿈.
pub(super) fn stop_reason(text: &str) -> String {
    let lower = text.to_lowercase();
    if lower.contains("memory") || lower.contains("out of memory") {
        return EXECUTE_MEMORY_EXCEEDED.to_owned();
    }
    if lower.contains("stack") {
        return EXECUTE_STACK_EXCEEDED.to_owned();
    }
    if lower.contains("syntax") {
        return EXECUTE_SYNTAX_FAILED.to_owned();
    }
    EXECUTE_VALUE_FAILED.to_owned()
}
