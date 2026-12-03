//! 두 파일 저장 순서. 검증된 본문을 자격 → 설정 순으로 교체함.

use std::path::Path;

use crate::config::save::credentials::write_credentials_atomic;
use crate::config::save::error::ConfigSaveError;
use crate::jsonc::write_text_atomic;

/// 이미 검증된 자격·설정 본문을 자격 → 설정 순으로 교체함.
/// 자격만 바뀐 뒤 설정 교체에 걸리면 부분 실패로 밝힘.
pub fn replace_credentials_then_config(
    credentials: Option<(&Path, &str)>,
    config: (&Path, &str),
) -> Result<(), ConfigSaveError> {
    let credentials_changed = if let Some((path, text)) = credentials {
        write_credentials_atomic(path, text)?;
        true
    } else {
        false
    };
    match write_text_atomic(config.0, config.1) {
        Ok(()) => Ok(()),
        Err(error) if credentials_changed => Err(ConfigSaveError::PartialAfterCredentials {
            source: Box::new(ConfigSaveError::Save(Box::new(error))),
        }),
        Err(error) => Err(ConfigSaveError::Save(Box::new(error))),
    }
}
