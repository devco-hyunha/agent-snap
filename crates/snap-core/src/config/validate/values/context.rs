//! `context` 값 검증. 키 2종과 1 이상 정수 확인(결정 79).

use serde_json::Map;
use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::config::validate::values::num::is_integer_at_least;
use crate::consts::limits::ALLOWED_CONTEXT_KEYS;
use crate::consts::threshold::THRESHOLD_PERCENT_MIN;
use crate::consts::threshold::THRESHOLD_TOKENS_MIN;
use crate::locale::validate::CONTEXT_BLOCK;

/// `context` 키 2종과 값. 모르는 키는 `context.<항목>` 이름으로 거부.
pub(super) fn check_context(context: Option<&Value>) -> Result<(), ValidationError> {
    let Some(context) = context.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    let Some(items) = context.as_object() else {
        return Err(ValidationError::ContextRejected {
            item: CONTEXT_BLOCK.to_owned(),
        });
    };
    check_context_items(items)
}

/// `context` 키 이름과 값 하나씩 확인. 퍼센트 상한(90)은 거부하지 않고 정규화가 클램프.
fn check_context_items(items: &Map<String, Value>) -> Result<(), ValidationError> {
    for (key, value) in items {
        let is_known = ALLOWED_CONTEXT_KEYS.contains(&key.as_str());
        if !is_known {
            return Err(ValidationError::ContextRejected {
                item: format!("context.{key}"),
            });
        }
        let min = match key.as_str() {
            "compact_percent" => THRESHOLD_PERCENT_MIN,
            _ => THRESHOLD_TOKENS_MIN,
        };
        if !is_integer_at_least(value, min) {
            return Err(ValidationError::ContextRejected {
                item: format!("context.{key}"),
            });
        }
    }
    Ok(())
}
