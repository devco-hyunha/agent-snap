//! 단발 실행 모델 선택 경로. 지정 이름이 있으면 이름 일치, 없으면 첫 모델.

use crate::config::types::Config;
use crate::config::types::EndpointConfig;
use crate::llm::SelectionTarget;
use crate::llm::find_target;
use crate::llm::parse_selection_key;
use crate::locale::run::RUN_MODEL_LIST_EMPTY;
use crate::run::select_error::SelectError;
use crate::run::target::select_first_target;

/// 설정에서 모델을 고름. `엔드포인트/모델` 형식이면 전체 엔드포인트에서, 그 밖은 첫 엔드포인트에서 고름.
/// 고를 모델이 하나도 없으면 빈 목록 오류, 이름이 맞지 않으면 후보 목록을 담은 오류.
pub fn select_model<'a>(
    config: &'a Config,
    requested: Option<&str>,
) -> Result<SelectionTarget<'a>, SelectError> {
    match requested {
        Some(name) if name.contains('/') => select_by_key(config, name),
        Some(name) => select_named(config, name),
        None => {
            select_first_target(config).ok_or(SelectError::Empty(RUN_MODEL_LIST_EMPTY.as_str()))
        }
    }
}

/// `엔드포인트/모델` 선택 키로 전체 엔드포인트에서 모델을 고름.
fn select_by_key<'a>(config: &'a Config, key: &str) -> Result<SelectionTarget<'a>, SelectError> {
    let candidates: Vec<String> = config
        .endpoints
        .iter()
        .flat_map(|ep| {
            ep.models
                .iter()
                .map(move |m| format!("{}/{}", ep.name, m.name))
        })
        .collect();
    let parsed = parse_selection_key(key).map_err(|_| SelectError::NotFound {
        requested: key.to_owned(),
        candidates: candidates.clone(),
    })?;
    find_target(config, &parsed).map_err(|_| SelectError::NotFound {
        requested: key.to_owned(),
        candidates,
    })
}

/// 첫 엔드포인트 아래에서 이름 일치로 모델을 고름. 없으면 후보 목록을 담은 오류.
fn select_named<'a>(config: &'a Config, name: &str) -> Result<SelectionTarget<'a>, SelectError> {
    let endpoint = config
        .endpoints
        .first()
        .ok_or(SelectError::Empty(RUN_MODEL_LIST_EMPTY.as_str()))?;
    let model = endpoint
        .models
        .iter()
        .find(|model| model.name == name)
        .ok_or_else(|| SelectError::NotFound {
            requested: name.to_owned(),
            candidates: model_names(endpoint),
        })?;
    Ok(SelectionTarget { endpoint, model })
}

/// 후보 모델 이름 목록을 뽑음.
fn model_names(endpoint: &EndpointConfig) -> Vec<String> {
    endpoint
        .models
        .iter()
        .map(|model| model.name.clone())
        .collect()
}
