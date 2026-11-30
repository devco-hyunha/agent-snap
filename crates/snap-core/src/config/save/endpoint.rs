//! `snap.jsonc`의 `endpoints`에 엔드포인트를 추가·수정·삭제함.
//! 저장 검증은 `save_config`, 항목 선택은 `select`. 키 칸은 만들지 않음.

use jsonc_parser::cst::CstInputValue;
use std::path::Path;

use crate::config::save::error::ConfigSaveError;
use crate::config::save::keys::BASE_URL_KEY;
use crate::config::save::keys::KIND_KEY;
use crate::config::save::keys::NAME_KEY;
use crate::config::save::select::endpoints_array;
use crate::config::save::select::find_endpoint;
use crate::config::save::select::find_endpoint_object;
use crate::config::save::select::replace_fields;
use crate::config::save::validated::save_config;
use crate::config::snap_file_in;

/// 이름·주소·`kind`로 `endpoints` 끝에 항목을 더함.
pub fn add_endpoint(
    config_dir: &Path,
    name: &str,
    base_url: &str,
    kind: &str,
) -> Result<(), ConfigSaveError> {
    let fields = endpoint_fields(name, base_url, kind);
    let error_path = snap_file_in(config_dir);
    save_config(config_dir, move |object| {
        let array = endpoints_array(object, &error_path)?;
        array.append(CstInputValue::Object(fields));
        Ok(())
    })
}

/// 같은 이름 항목의 주소·`kind`만 바꿈.
pub fn update_endpoint(
    config_dir: &Path,
    name: &str,
    base_url: &str,
    kind: &str,
) -> Result<(), ConfigSaveError> {
    let fields = endpoint_fields(name, base_url, kind);
    let target_name = name.trim().to_owned();
    let error_path = snap_file_in(config_dir);
    save_config(config_dir, move |object| {
        let array = endpoints_array(object, &error_path)?;
        let target = find_endpoint_object(&array, &target_name)?;
        replace_fields(&target, &fields);
        Ok(())
    })
}

/// 같은 이름 항목을 배열에서 제거함.
pub fn remove_endpoint(config_dir: &Path, name: &str) -> Result<(), ConfigSaveError> {
    let target_name = name.trim().to_owned();
    let error_path = snap_file_in(config_dir);
    save_config(config_dir, move |object| {
        let array = endpoints_array(object, &error_path)?;
        let target = find_endpoint(&array, &target_name)?;
        target.remove();
        Ok(())
    })
}

/// 추가·수정이 만드는 항목 칸. 키 칸은 없음.
fn endpoint_fields(name: &str, base_url: &str, kind: &str) -> Vec<(String, CstInputValue)> {
    [(NAME_KEY, name), (BASE_URL_KEY, base_url), (KIND_KEY, kind)]
        .map(|(key, value)| (key.to_owned(), CstInputValue::from(value.trim())))
        .to_vec()
}
