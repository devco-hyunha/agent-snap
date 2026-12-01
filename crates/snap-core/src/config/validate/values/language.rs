//! `language` 값 검증. 허용 언어 목록 안에 있는지 확인.

use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::consts::defaults::ALLOWED_LANGUAGES;

/// `language` 값이 허용값 안에 있는지 확인. 입력 값은 출력하지 않음.
pub(super) fn check_language(root: &Value) -> Result<(), ValidationError> {
    let Some(language) = root.get("language") else {
        return Ok(());
    };
    let Some(raw) = language.as_str() else {
        // 문자열이 아닌 언어 값은 형식 오류로 보냄.
        return Ok(());
    };
    let is_allowed = ALLOWED_LANGUAGES.contains(&raw);
    if is_allowed {
        return Ok(());
    }
    Err(ValidationError::Language)
}
