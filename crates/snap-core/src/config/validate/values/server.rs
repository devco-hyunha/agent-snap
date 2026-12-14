//! `server` 값 검증. 키 3종과 주소·포트·불 값 형식 확인.

use serde_json::Map;
use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::config::validate::values::num::is_integer_between;
use crate::consts::limits::ALLOWED_SERVER_KEYS;
use crate::consts::limits::SERVER_PORT_MAX;
use crate::consts::limits::SERVER_PORT_MIN;
use crate::locale::validate::SERVER_BLOCK;

/// `server` 블록 확인. 키 3종과 칸별 형식. 모르는 키는 `server.<항목>` 이름으로 거부.
pub(super) fn check_server(server: Option<&Value>) -> Result<(), ValidationError> {
    let Some(server) = server.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    let Some(items) = server.as_object() else {
        return Err(ValidationError::ServerRejected {
            item: SERVER_BLOCK.to_owned(),
        });
    };
    check_server_items(items)
}

/// `server` 키 이름과 값 하나씩 확인.
fn check_server_items(items: &Map<String, Value>) -> Result<(), ValidationError> {
    for (key, value) in items {
        let is_known = ALLOWED_SERVER_KEYS.contains(&key.as_str());
        if !is_known {
            return Err(ValidationError::ServerRejected {
                item: format!("server.{key}"),
            });
        }
        if !is_valid_server_value(key, value) {
            return Err(ValidationError::ServerRejected {
                item: format!("server.{key}"),
            });
        }
    }
    Ok(())
}

/// 키별 값 형식. 주소는 문자열, 포트는 정수 범위, 켜기는 참/거짓, 경로는 문자열.
fn is_valid_server_value(key: &str, value: &Value) -> bool {
    match key {
        "bind_address" => is_bind_address(value),
        "port" => is_integer_between(value, SERVER_PORT_MIN, SERVER_PORT_MAX),
        "tls_dir" => is_path_string(value),
        _ => value.is_boolean(),
    }
}

/// `bind_address` 값: 빈 값·앞뒤 공백이 없는 문자열. 주소 형식은 서버가 연결할 때 검증.
fn is_bind_address(value: &Value) -> bool {
    let Some(raw) = value.as_str() else {
        return false;
    };
    !raw.is_empty() && raw == raw.trim()
}

/// `tls_dir` 값: 없음을 뜻하는 null이거나 빈 값·앞뒤 공백이 없는 문자열.
/// 주소 검사와 책임을 섞지 않고 경로 문자열 검사만 직접 함.
fn is_path_string(value: &Value) -> bool {
    let Some(raw) = value.as_str() else {
        return value.is_null();
    };
    !raw.is_empty() && raw == raw.trim()
}
