//! 엔드포인트 이름 규칙 검증. trim한 값 기준 빈 값·`/`·중복 거부.
//! 모델 이름·`id` 규칙은 `model_names`가 담당.

use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::config::validate::model_names::check_models;
use crate::consts::limits::NAME_SEPARATOR;

/// 엔드포인트·모델 이름 규칙 확인.
pub fn check_names(root: &Value) -> Result<(), ValidationError> {
    let Some(endpoints) = root.get("endpoints").and_then(Value::as_array) else {
        return Ok(());
    };
    let mut used_endpoints: Vec<String> = Vec::new();
    for (index, endpoint) in endpoints.iter().enumerate() {
        check_endpoint(endpoint, index, &mut used_endpoints)?;
    }
    Ok(())
}

/// 엔드포인트 이름 하나와 그 아래 모델 이름 확인.
fn check_endpoint(
    endpoint: &Value,
    index: usize,
    used_endpoints: &mut Vec<String>,
) -> Result<(), ValidationError> {
    let Some(raw_name) = endpoint.get("name") else {
        return Err(ValidationError::EndpointNameMissing { index });
    };
    let Some(raw) = raw_name.as_str() else {
        // 문자열이 아닌 이름 값은 형식 오류로 보냄.
        return Ok(());
    };
    let name = raw.trim();
    if name.is_empty() {
        return Err(ValidationError::EmptyEndpointName { index });
    }
    if name.contains(NAME_SEPARATOR) {
        return Err(ValidationError::NameHasSeparator {
            name: name.to_owned(),
        });
    }
    if used_endpoints.iter().any(|used| used == name) {
        return Err(ValidationError::DuplicateEndpointName {
            endpoint: name.to_owned(),
        });
    }
    used_endpoints.push(name.to_owned());
    check_models(endpoint, name)
}
