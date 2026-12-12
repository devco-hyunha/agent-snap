//! 편집 결과를 검증한 뒤에만 저장함. 검증 규칙은 받은 창구가 정함.

use std::cell::RefCell;
use std::fs::read_to_string;
use std::path::Path;

use jsonc_parser::cst::CstObject;
use serde_json::Value;

use crate::config::save::error::ConfigSaveError;
use crate::config::snap_file_in;
use crate::config::validate::check_config;
use crate::jsonc::edit_jsonc;
use crate::jsonc::parse_jsonc;
use crate::jsonc::write_text_atomic;

/// 읽고 편집·검사까지 마친 본문. 디스크는 건드리지 않음.
pub(crate) fn prepare_validated(
    path: &Path,
    read: impl FnOnce(&Path) -> Result<String, ConfigSaveError>,
    edit: impl FnOnce(&CstObject) -> Result<(), ConfigSaveError>,
    check: impl FnOnce(&Value) -> Result<(), ConfigSaveError>,
) -> Result<String, ConfigSaveError> {
    let text = read(path)?;
    let edit_failure = RefCell::new(None);
    let edited = edit_jsonc(&text, |object| {
        let slot = &edit_failure;
        if let Err(error) = edit(object) {
            slot.replace(Some(error));
        }
    })
    .map_err(|e| ConfigSaveError::Jsonc(Box::new(e)))?;
    let failure = edit_failure.take();
    if let Some(error) = failure {
        return Err(error);
    }
    let value = parse_jsonc(&edited).map_err(|e| ConfigSaveError::Jsonc(Box::new(e)))?;
    check(&value)?;
    Ok(edited)
}

/// 읽고 편집한 뒤 검사 통과 때만 원자 저장.
/// 검사 실패·편집 실패면 파일을 건드리지 않음.
pub(crate) fn save_validated(
    path: &Path,
    read: impl FnOnce(&Path) -> Result<String, ConfigSaveError>,
    edit: impl FnOnce(&CstObject) -> Result<(), ConfigSaveError>,
    check: impl FnOnce(&Value) -> Result<(), ConfigSaveError>,
) -> Result<(), ConfigSaveError> {
    let edited = prepare_validated(path, read, edit, check)?;
    write_text_atomic(path, &edited).map_err(|e| ConfigSaveError::Save(Box::new(e)))
}

/// `snap.jsonc`를 `check_config`로 확인한 뒤에만 저장함.
pub(crate) fn save_config(
    config_dir: &Path,
    edit: impl FnOnce(&CstObject) -> Result<(), ConfigSaveError>,
) -> Result<(), ConfigSaveError> {
    let path = snap_file_in(config_dir);
    save_validated(&path, read_config_text, edit, |value| {
        check_config(value).map_err(|e| ConfigSaveError::Validation(Box::new(e)))
    })
}

/// `snap.jsonc` 텍스트 읽기. 없으면 읽기 실패. 읽기 정본은 이 함수 한곳만.
pub(crate) fn read_config_text(path: &Path) -> Result<String, ConfigSaveError> {
    read_to_string(path).map_err(|_| ConfigSaveError::Read {
        path: path.display().to_string(),
    })
}
