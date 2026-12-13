//! 서버 토큰 자격 읽기 창구. 환경 변수 우선, 없으면 자격 파일 `server_token` 칸.
//! 결정 2(자격 파일·환경 변수), 결정 70(`SNAP_` 접두 관례).

use std::env::var;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::config::credentials::credentials_path;
use crate::config::secret_string::SecretString;
use crate::consts::auth::AUTH_TOKEN_ENV_KEY;
use crate::consts::auth::AUTH_TOKEN_KEY;
use crate::jsonc::decode_bytes;
use crate::jsonc::parse_jsonc;
use crate::locale::server::AUTH_TOKEN_EMPTY;
use crate::locale::server::AUTH_TOKEN_MISSING;
use crate::locale::server::AUTH_TOKEN_SHAPE_FAILED;

/// 서버 토큰 읽기 실패 상태. 토큰 값은 밝히지 않음.
#[derive(Debug, PartialEq, Eq)]
pub enum AuthCredentialError {
    /// 토큰이 환경 변수·자격 파일 어디에도 없음.
    Missing,

    /// 토큰이 있는데 비어 있음.
    Empty,

    /// 자격 파일의 `server_token` 칸이 문자열이 아님.
    InvalidShape,

    /// 자격 파일을 읽거나 해석하지 못함.
    Unreadable,
}

impl std::fmt::Display for AuthCredentialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(f, "{AUTH_TOKEN_MISSING}"),
            Self::Empty => write!(f, "{AUTH_TOKEN_EMPTY}"),
            Self::InvalidShape => write!(f, "{AUTH_TOKEN_SHAPE_FAILED}"),
            Self::Unreadable => write!(f, "{AUTH_TOKEN_SHAPE_FAILED}"),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for AuthCredentialError {}

/// 환경 변수에서 토큰을 읽음. 미설정·빈 값은 없음.
fn token_from_env() -> Option<String> {
    var(AUTH_TOKEN_ENV_KEY)
        .ok()
        .filter(|value| !value.is_empty())
}

/// 텍스트에서 토큰 칸을 정함. 빈 값은 `Empty`, 문자열이 아니면 `InvalidShape`.
pub fn auth_token_from_str(text: &str) -> Result<Option<SecretString>, AuthCredentialError> {
    let value = parse_jsonc(text).map_err(|_| AuthCredentialError::Unreadable)?;
    match value.get(AUTH_TOKEN_KEY) {
        None | Some(Value::Null) => Ok(None),
        Some(raw) => match raw.as_str() {
            Some("") => Err(AuthCredentialError::Empty),
            Some(token) => Ok(Some(SecretString::new(token.to_owned()))),
            None => Err(AuthCredentialError::InvalidShape),
        },
    }
}

/// 자격 파일에서 토큰 칸을 읽어 옴. 파일 없음·칸 없음은 없음.
fn token_from_file(config_dir: &Path) -> Result<Option<SecretString>, AuthCredentialError> {
    let path = credentials_path(config_dir);
    let Ok(bytes) = fs::read(&path) else {
        return Ok(None);
    };
    let text = decode_bytes(&bytes).map_err(|_| AuthCredentialError::Unreadable)?;
    auth_token_from_str(&text)
}

/// 설정 폴더로 서버 토큰을 읽음. 환경 변수 우선, 없으면 자격 파일.
/// 둘 다 없으면 `Missing`. 토큰 값은 로그·오류 문구에 남기지 않음.
pub fn read_auth_token(config_dir: &Path) -> Result<SecretString, AuthCredentialError> {
    if let Some(value) = token_from_env() {
        return Ok(SecretString::new(value));
    }
    token_from_file(config_dir)?.ok_or(AuthCredentialError::Missing)
}
