//! 자격 파일에서 `api_keys` 항목을 고름.
//! 없는 칸은 객체로 생성. 객체가 아닌 칸은 거부. 대상 없으면 이름만 밝힘.

use jsonc_parser::cst::CstObject;
use jsonc_parser::cst::CstObjectProp;
use std::path::Path;

use crate::config::save::error::ConfigSaveError;
use crate::config::save::errors::api_keys_not_object;
use crate::config::save::errors::endpoint_not_found;
use crate::consts::defaults::API_KEYS_KEY;

/// 최상위 객체에서 `api_keys` 객체를 얻음.
/// 없는 칸은 빈 객체로 생성. 객체가 아니면 거부.
pub(super) fn api_keys_object(
    object: &CstObject,
    path: &Path,
) -> Result<CstObject, ConfigSaveError> {
    object
        .object_value_or_create(API_KEYS_KEY)
        .ok_or_else(|| api_keys_not_object(path))
}

/// trim한 엔드포인트 이름으로 키 항목을 찾음.
pub(super) fn find_key(object: &CstObject, name: &str) -> Result<CstObjectProp, ConfigSaveError> {
    let target = name.trim();
    let found = object
        .properties()
        .into_iter()
        .find(|prop| prop.decoded_name().is_some_and(|key| key.trim() == target));
    found.ok_or_else(|| endpoint_not_found(name))
}
