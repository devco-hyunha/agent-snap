//! 최상위 `usage` 및 캐시 적중 토큰(`prompt_tokens_details.cached_tokens`·`timings.cache_n`) 추출.

use serde_json::Value;

use crate::llm::delta::types::Usage;

/// 최상위 `usage` 객체를 사용량으로 옮김. 객체가 없으면 없음.
pub(super) fn usage_of(value: &Value) -> Option<Usage> {
    let object = value.get("usage")?.as_object()?;
    let cached_tokens = object
        .get("prompt_tokens_details")
        .and_then(Value::as_object)
        .and_then(|details| number(details, "cached_tokens"))
        .or_else(|| {
            value
                .get("timings")
                .and_then(Value::as_object)
                .and_then(|timings| number(timings, "cache_n"))
        });
    Some(Usage {
        prompt_tokens: number(object, "prompt_tokens"),
        completion_tokens: number(object, "completion_tokens"),
        total_tokens: number(object, "total_tokens"),
        cached_tokens,
    })
}

/// 숫자 필드 하나를 읽음. 숫자가 아니면 없음.
fn number(object: &serde_json::Map<String, Value>, key: &str) -> Option<u64> {
    object.get(key)?.as_u64()
}
