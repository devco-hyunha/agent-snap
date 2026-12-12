//! 자격 파일을 읽고 해석함.

use std::fs::read;
use std::path::Path;

use serde_json::Map;
use serde_json::Value;

use crate::config::credentials::error::CredentialsError;
use crate::config::credentials::shape::api_keys_from_value;
use crate::consts::defaults::CREDENTIALS_FILE_NAME;
use crate::jsonc::decode_bytes;
use crate::jsonc::parse_jsonc;

/// 자격 파일을 바이트로 읽어 인코딩별로 연 뒤 해석. 없으면 `MissingFile`.
pub fn read_credentials(config_dir: &Path) -> Result<Map<String, Value>, CredentialsError> {
    let path = credentials_path(config_dir);
    let bytes = read(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => CredentialsError::MissingFile {
            path: path.display().to_string(),
        },
        _ => CredentialsError::ReadFailed {
            path: path.display().to_string(),
        },
    })?;
    let text = decode_bytes(&bytes).map_err(|e| CredentialsError::EncodingFailed {
        path: path.display().to_string(),
        encoding: e.encoding.label(),
    })?;
    credentials_from_str(&text, &path)
}

/// 자격 파일 텍스트를 해석함. 경로는 오류 문구용.
pub fn credentials_from_str(
    text: &str,
    path_display: &Path,
) -> Result<Map<String, Value>, CredentialsError> {
    let value = parse_jsonc(text).map_err(|e| CredentialsError::ParseFailed {
        path: path_display.display().to_string(),
        line: e.line(),
    })?;
    api_keys_from_value(&value, path_display)
}

/// 설정 폴더 안 자격 파일 경로.
pub fn credentials_path(config_dir: &Path) -> std::path::PathBuf {
    config_dir.join(CREDENTIALS_FILE_NAME)
}
