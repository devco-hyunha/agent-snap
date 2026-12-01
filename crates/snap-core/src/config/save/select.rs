//! `snap.jsonc`에서 항목을 고름.
//! 없는 배열은 생성. 배열이 아닌 칸은 거부. 대상 없으면 이름만 밝힘.

use jsonc_parser::cst::CstArray;
use jsonc_parser::cst::CstInputValue;
use jsonc_parser::cst::CstNode;
use jsonc_parser::cst::CstObject;
use std::path::Path;

use crate::config::save::error::ConfigSaveError;
use crate::config::save::errors::endpoint_not_found;
use crate::config::save::errors::endpoints_not_array;
use crate::config::save::errors::model_not_found;
use crate::config::save::errors::models_not_array;
use crate::config::save::keys::ENDPOINTS_KEY;
use crate::config::save::keys::MODELS_KEY;
use crate::config::save::keys::NAME_KEY;

/// 최상위 객체에서 `endpoints` 배열을 얻음.
/// 없는 칸은 빈 배열로 생성. 배열이 아니면 거부.
pub(super) fn endpoints_array(
    object: &CstObject,
    path: &Path,
) -> Result<CstArray, ConfigSaveError> {
    object
        .array_value_or_create(ENDPOINTS_KEY)
        .ok_or_else(|| endpoints_not_array(path))
}

/// trim한 이름으로 엔드포인트 항목을 찾음.
pub(super) fn find_endpoint(array: &CstArray, name: &str) -> Result<CstNode, ConfigSaveError> {
    find_element(array, name).ok_or_else(|| endpoint_not_found(name))
}

/// trim한 이름으로 엔드포인트 객체를 찾음.
pub(super) fn find_endpoint_object(
    array: &CstArray,
    name: &str,
) -> Result<CstObject, ConfigSaveError> {
    let target = find_endpoint(array, name)?;
    target.as_object().ok_or_else(|| endpoint_not_found(name))
}

/// 엔드포인트 객체에서 `models` 배열을 얻음.
/// 없는 칸은 빈 배열로 생성. 배열이 아니면 거부.
pub(super) fn models_array(
    endpoint: &CstObject,
    endpoint_name: &str,
) -> Result<CstArray, ConfigSaveError> {
    endpoint
        .array_value_or_create(MODELS_KEY)
        .ok_or_else(|| models_not_array(endpoint_name))
}

/// trim한 이름으로 모델 항목을 찾음.
pub(super) fn find_model(array: &CstArray, name: &str) -> Result<CstNode, ConfigSaveError> {
    find_element(array, name).ok_or_else(|| model_not_found(name))
}

/// trim한 이름으로 모델 객체를 찾음.
pub(super) fn find_model_object(
    array: &CstArray,
    name: &str,
) -> Result<CstObject, ConfigSaveError> {
    let target = find_model(array, name)?;
    target.as_object().ok_or_else(|| model_not_found(name))
}

/// 같은 이름 칸의 값만 바꿈. 없는 칸은 끝에 더함.
pub(super) fn replace_fields(object: &CstObject, fields: &[(String, CstInputValue)]) {
    for (key, value) in fields {
        let Some(prop) = object.get(key) else {
            object.append(key, value.clone());
            continue;
        };
        prop.replace_with(key, value.clone());
    }
}

/// 배열에서 trim한 `name`과 같은 항목을 고름.
fn find_element(array: &CstArray, name: &str) -> Option<CstNode> {
    let is_target = |element: &CstNode| element_name(element).is_some_and(|found| found == name);
    array.elements().into_iter().find(is_target)
}

/// 항목 안 `name` 값(trim). 엔드포인트·모델 공통.
fn element_name(element: &CstNode) -> Option<String> {
    element
        .as_object()?
        .get(NAME_KEY)?
        .value()?
        .as_string_lit()?
        .decoded_value()
        .ok()
        .map(|name| name.trim().to_owned())
}
