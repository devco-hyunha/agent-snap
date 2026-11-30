//! `endpoints[].models`에 모델을 추가·수정·삭제함.
//! 저장 검증은 `save_config`, 항목 선택은 `select`.

use jsonc_parser::cst::CstInputValue;
use std::path::Path;

use crate::config::save::error::ConfigSaveError;
use crate::config::save::keys::CONTEXT_WINDOW_KEY;
use crate::config::save::keys::ID_KEY;
use crate::config::save::keys::NAME_KEY;
use crate::config::save::keys::REASONING_KEY;
use crate::config::save::model::changes::ModelChanges;
use crate::config::save::select::endpoints_array;
use crate::config::save::select::find_endpoint_object;
use crate::config::save::select::find_model;
use crate::config::save::select::find_model_object;
use crate::config::save::select::models_array;
use crate::config::save::select::replace_fields;
use crate::config::save::validated::save_config;
use crate::config::snap_file_in;

/// 엔드포인트의 `models` 끝에 항목을 더함.
/// `context_window`가 `None`이면 칸을 만들지 않음.
pub fn add_model(
    config_dir: &Path,
    endpoint_name: &str,
    name: &str,
    id: &str,
    context_window: Option<u64>,
) -> Result<(), ConfigSaveError> {
    let fields = model_fields(name, id, context_window);
    let endpoint = endpoint_name.trim().to_owned();
    let error_path = snap_file_in(config_dir);
    save_config(config_dir, move |object| {
        let endpoints = endpoints_array(object, &error_path)?;
        let target = find_endpoint_object(&endpoints, &endpoint)?;
        let models = models_array(&target, &endpoint)?;
        models.append(CstInputValue::Object(fields));
        Ok(())
    })
}

/// 같은 엔드포인트·이름 모델의 `changes` 칸만 바꿈.
pub fn update_model(
    config_dir: &Path,
    endpoint_name: &str,
    model_name: &str,
    changes: &ModelChanges,
) -> Result<(), ConfigSaveError> {
    let fields = change_fields(changes);
    let endpoint = endpoint_name.trim().to_owned();
    let model = model_name.trim().to_owned();
    let error_path = snap_file_in(config_dir);
    save_config(config_dir, move |object| {
        let endpoints = endpoints_array(object, &error_path)?;
        let target = find_endpoint_object(&endpoints, &endpoint)?;
        let models = models_array(&target, &endpoint)?;
        let found = find_model_object(&models, &model)?;
        replace_fields(&found, &fields);
        Ok(())
    })
}

/// 같은 엔드포인트·이름 모델 항목을 제거함.
pub fn remove_model(
    config_dir: &Path,
    endpoint_name: &str,
    model_name: &str,
) -> Result<(), ConfigSaveError> {
    let endpoint = endpoint_name.trim().to_owned();
    let model = model_name.trim().to_owned();
    let error_path = snap_file_in(config_dir);
    save_config(config_dir, move |object| {
        let endpoints = endpoints_array(object, &error_path)?;
        let target = find_endpoint_object(&endpoints, &endpoint)?;
        let models = models_array(&target, &endpoint)?;
        let found = find_model(&models, &model)?;
        found.remove();
        Ok(())
    })
}

/// 추가가 만드는 모델 칸. `context_window`가 없으면 칸을 만들지 않음.
fn model_fields(name: &str, id: &str, context_window: Option<u64>) -> Vec<(String, CstInputValue)> {
    let mut fields = vec![
        (NAME_KEY.to_owned(), CstInputValue::from(name.trim())),
        (ID_KEY.to_owned(), CstInputValue::from(id.trim())),
    ];
    if let Some(window) = context_window {
        fields.push((CONTEXT_WINDOW_KEY.to_owned(), CstInputValue::from(window)));
    }
    fields
}

/// 수정이 바꿀 칸. `None`인 칸은 목록에 넣지 않음.
fn change_fields(changes: &ModelChanges) -> Vec<(String, CstInputValue)> {
    let mut fields = Vec::new();
    if let Some(id) = &changes.id {
        fields.push((ID_KEY.to_owned(), CstInputValue::from(id.trim())));
    }
    if let Some(window) = changes.context_window {
        fields.push((CONTEXT_WINDOW_KEY.to_owned(), CstInputValue::from(window)));
    }
    if let Some(reasoning) = &changes.reasoning {
        fields.push((
            REASONING_KEY.to_owned(),
            CstInputValue::from(reasoning.trim()),
        ));
    }
    fields
}
