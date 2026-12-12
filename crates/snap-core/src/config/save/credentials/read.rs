//! 자격 파일 텍스트를 읽음. 없으면 새 파일 밑바탕을 씀.

use std::fs::read_to_string;
use std::path::Path;

use crate::config::save::error::ConfigSaveError;
use crate::consts::defaults::API_KEYS_KEY;

/// 자격 파일이 없을 때 쓰는 밑바탕 텍스트.
/// 칸 이름은 `API_KEYS_KEY`로만 조립.
fn new_credentials_text() -> String {
    format!("{{\n  \"{API_KEYS_KEY}\": {{}}\n}}")
}

/// 자격 파일 텍스트를 읽음. 없으면 새 파일 밑바탕.
pub(super) fn read_credentials_text(path: &Path) -> Result<String, ConfigSaveError> {
    match read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(new_credentials_text()),
        Err(_) => Err(ConfigSaveError::Read {
            path: path.display().to_string(),
        }),
    }
}
