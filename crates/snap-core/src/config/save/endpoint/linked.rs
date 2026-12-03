//! 엔드포인트 이름 변경·삭제의 자격 연동 커밋.
//! 검증 → 자격 교체 → 설정 교체. 검증 실패면 두 파일 그대로.

use std::fs::read_to_string;
use std::path::Path;

use jsonc_parser::cst::CstInputValue;
use jsonc_parser::cst::CstObject;

use crate::config::credentials::credentials_path;
use crate::config::save::credentials::prepare_remove_key;
use crate::config::save::credentials::prepare_rename_key;
use crate::config::save::error::ConfigSaveError;
use crate::config::save::keys::NAME_KEY;
use crate::config::save::pair::replace_credentials_then_config;
use crate::config::save::select::endpoints_array;
use crate::config::save::select::find_endpoint;
use crate::config::save::select::find_endpoint_object;
use crate::config::save::select::replace_fields;
use crate::config::save::validated::prepare_validated;
use crate::config::snap_file_in;
use crate::config::validate::check_config;

/// 엔드포인트 이름을 바꾸고, 자격 키 이름도 함께 바꿈.
/// 자격 키가 없으면 설정 이름만 바꿈.
pub fn rename_endpoint(
    config_dir: &Path,
    old_name: &str,
    new_name: &str,
) -> Result<(), ConfigSaveError> {
    let from = old_name.trim().to_owned();
    let to = new_name.trim().to_owned();
    if from == to {
        return Ok(());
    }
    let credentials = prepare_rename_key(config_dir, &from, &to)?;
    let config_text = prepare_rename_config(config_dir, &from, &to)?;
    commit_linked(config_dir, credentials.as_deref(), &config_text)
}

/// 같은 이름 항목을 배열에서 제거하고, 자격 키도 함께 지움.
/// 자격 키가 없으면 설정 항목만 지움.
pub fn remove_endpoint(config_dir: &Path, name: &str) -> Result<(), ConfigSaveError> {
    let target_name = name.trim().to_owned();
    let credentials = prepare_remove_key(config_dir, &target_name)?;
    let config_text = prepare_remove_config(config_dir, &target_name)?;
    commit_linked(config_dir, credentials.as_deref(), &config_text)
}

/// 검증된 자격·설정 본문을 자격 → 설정 순으로 교체함.
fn commit_linked(
    config_dir: &Path,
    credentials: Option<&str>,
    config_text: &str,
) -> Result<(), ConfigSaveError> {
    let credentials_path = credentials_path(config_dir);
    let config_path = snap_file_in(config_dir);
    let credentials = credentials.map(|text| (credentials_path.as_path(), text));
    replace_credentials_then_config(credentials, (config_path.as_path(), config_text))
}

/// 엔드포인트 이름 변경 설정 본문을 검증까지 준비함.
fn prepare_rename_config(
    config_dir: &Path,
    from: &str,
    to: &str,
) -> Result<String, ConfigSaveError> {
    let from = from.to_owned();
    let to = to.to_owned();
    let error_path = snap_file_in(config_dir);
    prepare_config(config_dir, move |object| {
        let array = endpoints_array(object, &error_path)?;
        let target = find_endpoint_object(&array, &from)?;
        let fields = [(NAME_KEY.to_owned(), CstInputValue::from(to.as_str()))];
        replace_fields(&target, &fields);
        Ok(())
    })
}

/// 엔드포인트 삭제 설정 본문을 검증까지 준비함.
fn prepare_remove_config(config_dir: &Path, name: &str) -> Result<String, ConfigSaveError> {
    let target_name = name.to_owned();
    let error_path = snap_file_in(config_dir);
    prepare_config(config_dir, move |object| {
        let array = endpoints_array(object, &error_path)?;
        let target = find_endpoint(&array, &target_name)?;
        target.remove();
        Ok(())
    })
}

/// 설정 파일을 읽어 편집·검사까지 마친 본문.
fn prepare_config(
    config_dir: &Path,
    edit: impl FnOnce(&CstObject) -> Result<(), ConfigSaveError>,
) -> Result<String, ConfigSaveError> {
    let path = snap_file_in(config_dir);
    prepare_validated(
        &path,
        |path| {
            read_to_string(path).map_err(|_| ConfigSaveError::Read {
                path: path.display().to_string(),
            })
        },
        edit,
        |value| check_config(value).map_err(|e| ConfigSaveError::Validation(Box::new(e))),
    )
}
