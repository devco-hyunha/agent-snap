//! 검증 값 정규화(결정 79). 퍼센트 90 상한 초과분을 90으로 강제 클램프(거부가 아니라 클램프).

use serde_json::Value;

use crate::consts::threshold::THRESHOLD_PERCENT_MAX;

/// `context.compact_percent` 값 정규화. 90을 넘는 값은 90으로 바꿈.
pub fn clamp_threshold_percent(root: &mut Value) {
    let Some(value) = root
        .get_mut("context")
        .and_then(|context| context.get_mut("compact_percent"))
    else {
        return;
    };
    let Some(number) = value.as_u64() else {
        return;
    };
    if number > THRESHOLD_PERCENT_MAX {
        *value = Value::from(THRESHOLD_PERCENT_MAX);
    }
}
