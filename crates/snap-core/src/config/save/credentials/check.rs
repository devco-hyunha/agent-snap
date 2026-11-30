//! 저장 직전 자격 구조를 검사함.
//! 규칙 정본은 `api_keys_from_value`.

use serde_json::Value;
use std::path::Path;

use crate::config::credentials::api_keys_from_value;
use crate::config::save::error::ConfigSaveError;

/// 편집 결과를 자격 구조 검사에 견줌. 실패면 저장 거부.
pub(super) fn check_credentials(value: &Value, path: &Path) -> Result<(), ConfigSaveError> {
    api_keys_from_value(value, path)
        .map(|_| ())
        .map_err(|e| ConfigSaveError::Credentials(Box::new(e)))
}
