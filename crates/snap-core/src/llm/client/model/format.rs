//! 모델 목록 응답에서 `data` 배열의 문자열 `id`만 모음.
//! 나머지 필드는 읽지 않고 응답 원문은 오류에 넣지 않음.

use serde_json::Value;

use crate::consts::request::DATA_KEY;
use crate::consts::request::ID_KEY;
use crate::llm::client::model::error::ModelsFormatError;

use super::error::ModelsFormatProblem;

/// 모델 목록 응답에서 `data`의 문자열 `id`만 모아 돌림.
/// 빈 `data`는 빈 목록. 형식 깨짐은 오류.
pub fn collect_ids(response: &Value) -> Result<Vec<String>, ModelsFormatError> {
    let Some(data) = response.get(DATA_KEY) else {
        return Err(ModelsFormatError::new(ModelsFormatProblem::DataMissing));
    };
    let Some(items) = data.as_array() else {
        return Err(ModelsFormatError::new(ModelsFormatProblem::DataMissing));
    };
    ids_of(items)
}

/// `data` 항목에서 `id` 문자열만 순서대로 모음.
fn ids_of(items: &[Value]) -> Result<Vec<String>, ModelsFormatError> {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| id_of(item, index))
        .collect()
}

/// 항목 하나에서 `id` 문자열만. 없거나 비문자열이면 형식 오류.
fn id_of(item: &Value, index: usize) -> Result<String, ModelsFormatError> {
    let id = item.get(ID_KEY).and_then(Value::as_str);
    let Some(id) = id else {
        return Err(ModelsFormatError::new(ModelsFormatProblem::IdNotString {
            index,
        }));
    };
    Ok(id.to_owned())
}
