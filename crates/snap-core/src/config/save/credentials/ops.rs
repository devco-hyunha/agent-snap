//! `credentials.jsonc`의 `api_keys`에 키를 추가·수정·삭제·이름 변경함.
//! 저장 검증은 `save_validated`, 항목 선택은 `select`. 키 값은 이 파일에만 씀.

use jsonc_parser::cst::CstInputValue;
use jsonc_parser::cst::CstObject;
use std::path::Path;

use crate::config::credentials::credentials_path;
use crate::config::save::credentials::check::check_credentials;
use crate::config::save::credentials::read::read_credentials_text;
use crate::config::save::credentials::select::api_keys_object;
use crate::config::save::credentials::select::find_key;
use crate::config::save::credentials::write_credentials_atomic;
use crate::config::save::error::ConfigSaveError;
use crate::config::save::errors::endpoint_not_found;
use crate::config::save::validated::prepare_validated;

/// 엔드포인트 이름과 키를 `api_keys`에 더함.
/// 파일이 없으면 `api_keys` 객체를 가진 새 파일로 만듦.
pub fn add_key(config_dir: &Path, endpoint: &str, key: &str) -> Result<(), ConfigSaveError> {
    let name = endpoint.trim().to_owned();
    let value = key.trim().to_owned();
    save_credentials(config_dir, move |object| {
        let keys = api_keys_object(object, &credentials_path(config_dir))?;
        keys.append(&name, CstInputValue::from(value));
        Ok(())
    })
}

/// 같은 엔드포인트 항목의 키 값만 바꿈.
pub fn update_key(config_dir: &Path, endpoint: &str, key: &str) -> Result<(), ConfigSaveError> {
    let name = endpoint.trim().to_owned();
    let value = key.trim().to_owned();
    save_credentials(config_dir, move |object| {
        let keys = api_keys_object(object, &credentials_path(config_dir))?;
        let target = find_key(&keys, &name)?;
        target.set_value(CstInputValue::from(value));
        Ok(())
    })
}

/// 같은 엔드포인트 키 이름만 바꿈. 키 값은 그대로 둠.
pub fn rename_key(
    config_dir: &Path,
    old_name: &str,
    new_name: &str,
) -> Result<(), ConfigSaveError> {
    let from = old_name.trim().to_owned();
    let to = new_name.trim().to_owned();
    if from == to {
        return Ok(());
    }
    save_credentials(config_dir, move |object| {
        let keys = api_keys_object(object, &credentials_path(config_dir))?;
        let target = find_key(&keys, &from)?;
        let value = target
            .value()
            .and_then(|node| node.as_string_lit())
            .and_then(|lit| lit.decoded_value().ok())
            .ok_or_else(|| endpoint_not_found(&from))?;
        target.replace_with(&to, CstInputValue::from(value));
        Ok(())
    })
}

/// 같은 엔드포인트 항목을 `api_keys`에서 제거함.
pub fn remove_key(config_dir: &Path, endpoint: &str) -> Result<(), ConfigSaveError> {
    let name = endpoint.trim().to_owned();
    save_credentials(config_dir, move |object| {
        let keys = api_keys_object(object, &credentials_path(config_dir))?;
        let target = find_key(&keys, &name)?;
        target.remove();
        Ok(())
    })
}

/// 자격 키 이름 변경 본문을 검증까지 준비함. 키가 없으면 `None`.
pub(crate) fn prepare_rename_key(
    config_dir: &Path,
    old_name: &str,
    new_name: &str,
) -> Result<Option<String>, ConfigSaveError> {
    let from = old_name.trim().to_owned();
    let to = new_name.trim().to_owned();
    if from == to {
        return Ok(None);
    }
    match prepare_credentials(config_dir, move |object| {
        let keys = api_keys_object(object, &credentials_path(config_dir))?;
        let target = find_key(&keys, &from)?;
        let value = target
            .value()
            .and_then(|node| node.as_string_lit())
            .and_then(|lit| lit.decoded_value().ok())
            .ok_or_else(|| endpoint_not_found(&from))?;
        target.replace_with(&to, CstInputValue::from(value));
        Ok(())
    }) {
        Ok(text) => Ok(Some(text)),
        Err(ConfigSaveError::EndpointNotFound { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}

/// 자격 키 삭제 본문을 검증까지 준비함. 키가 없으면 `None`.
pub(crate) fn prepare_remove_key(
    config_dir: &Path,
    endpoint: &str,
) -> Result<Option<String>, ConfigSaveError> {
    let name = endpoint.trim().to_owned();
    match prepare_credentials(config_dir, move |object| {
        let keys = api_keys_object(object, &credentials_path(config_dir))?;
        let target = find_key(&keys, &name)?;
        target.remove();
        Ok(())
    }) {
        Ok(text) => Ok(Some(text)),
        Err(ConfigSaveError::EndpointNotFound { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}

/// 자격 파일을 읽어 편집한 뒤 구조 검사 통과 때만 원자 저장.
fn save_credentials(
    config_dir: &Path,
    edit: impl FnOnce(&CstObject) -> Result<(), ConfigSaveError>,
) -> Result<(), ConfigSaveError> {
    let path = credentials_path(config_dir);
    let edited = prepare_credentials(config_dir, edit)?;
    write_credentials_atomic(&path, &edited)
}

/// 자격 파일을 읽어 편집·검사까지 마친 본문.
fn prepare_credentials(
    config_dir: &Path,
    edit: impl FnOnce(&CstObject) -> Result<(), ConfigSaveError>,
) -> Result<String, ConfigSaveError> {
    let path = credentials_path(config_dir);
    let check_path = path.clone();
    prepare_validated(&path, read_credentials_text, edit, move |value| {
        check_credentials(value, &check_path)
    })
}
