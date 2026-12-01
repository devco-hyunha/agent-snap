//! 최상위 `usage` 추출. 사용량 칸이 바뀔 때만 바뀌는 책임.
//! `delta` 필드 추출은 `parse`가 담당.

use serde_json::Value;

use crate::llm::delta::types::Usage;

/// 최상위 `usage` 객체를 사용량으로 옮김. 객체가 없으면 없음.
pub(super) fn usage_of(value: &Value) -> Option<Usage> {
    let object = value.get("usage")?.as_object()?;
    Some(Usage {
        prompt_tokens: number(object, "prompt_tokens"),
        completion_tokens: number(object, "completion_tokens"),
        total_tokens: number(object, "total_tokens"),
    })
}

/// 숫자 필드 하나를 읽음. 숫자가 아니면 없음.
fn number(object: &serde_json::Map<String, Value>, key: &str) -> Option<u64> {
    object.get(key)?.as_u64()
}
