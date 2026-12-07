//! `search` 값 검증. 주소 칸 2종과 키 칸 1종의 형식 확인.

use serde_json::Map;
use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::consts::limits::ALLOWED_SEARCH_KEYS;
use crate::consts::limits::ALLOWED_URL_SCHEMES;
use crate::consts::search_web::SEARCH_KEY_KEY;
use crate::locale::validate::SEARCH_BLOCK;

/// `search` 블록 확인. 키 3종과 칸별 형식. 모르는 키는 `search.<항목>` 이름으로 거부.
pub(super) fn check_search(search: Option<&Value>) -> Result<(), ValidationError> {
    let Some(search) = search.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    let Some(items) = search.as_object() else {
        return Err(ValidationError::SearchRejected {
            item: SEARCH_BLOCK.to_owned(),
        });
    };
    check_search_items(items)
}

/// `search` 키 이름과 값 하나씩 확인. 주소 칸은 주소 형식, 키 칸은 문자열 형식.
fn check_search_items(items: &Map<String, Value>) -> Result<(), ValidationError> {
    for (key, value) in items {
        let is_known = ALLOWED_SEARCH_KEYS.contains(&key.as_str());
        if !is_known {
            return Err(ValidationError::SearchRejected {
                item: format!("search.{key}"),
            });
        }
        let is_valid = if key == SEARCH_KEY_KEY {
            is_key_string(value)
        } else {
            is_search_url(value)
        };
        if !is_valid {
            return Err(ValidationError::SearchRejected {
                item: format!("search.{key}"),
            });
        }
    }
    Ok(())
}

/// `url`·`service_url` 값: 문자열이고 빈 값·앞뒤 공백·끝 슬래시 없이 `http`·`https` 주소.
fn is_search_url(value: &Value) -> bool {
    let Some(raw) = value.as_str() else {
        return false;
    };
    let has_space = raw != raw.trim();
    let has_slash_tail = raw.ends_with('/');
    let lower = raw.to_ascii_lowercase();
    let has_scheme = ALLOWED_URL_SCHEMES
        .iter()
        .any(|scheme| lower.starts_with(scheme));
    !raw.is_empty() && !has_space && !has_slash_tail && has_scheme
}

/// `key` 값: 문자열이고 빈 값·앞뒤 공백이 없는 값.
fn is_key_string(value: &Value) -> bool {
    let Some(raw) = value.as_str() else {
        return false;
    };
    !raw.is_empty() && raw == raw.trim()
}
