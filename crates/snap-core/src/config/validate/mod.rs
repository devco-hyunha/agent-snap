//! 설정 검증. 엔드포인트 이름·모델 이름·거부 칸·값 규칙·정규화·trim 정규화를 파일로 나눔.
mod clamp;
mod error;
mod fields;
mod model_names;
mod names;
mod normalize;
mod values;

pub use error::ValidationError;
pub use normalize::trim_names;

use serde_json::Value;

use crate::config::validate::clamp::clamp_threshold_percent;
use crate::config::validate::fields::check_rejected_fields;
use crate::config::validate::names::check_names;
use crate::config::validate::values::check_values;

/// 해석된 설정 값 전체 확인. 첫 거부만 밝힘.
pub fn check_config(root: &Value) -> Result<(), ValidationError> {
    check_rejected_fields(root)?;
    check_names(root)?;
    check_values(root)?;
    Ok(())
}

/// 검증 통과 뒤 값 정규화. 지금은 임계 퍼센트 90 상한 클램프(결정 79).
pub fn normalize_values(root: &mut Value) {
    clamp_threshold_percent(root);
}
