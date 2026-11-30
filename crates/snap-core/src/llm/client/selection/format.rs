//! 선택 키 문자열 형식만 해석함.

use crate::consts::limits::NAME_SEPARATOR;
use crate::llm::client::selection::error::SelectionError;
use crate::llm::client::selection::error::SelectionFormatProblem;
use crate::llm::client::selection::key::SelectionKey;

/// `엔드포인트이름/모델이름` 문자열을 선택 키로 해석함.
/// 구분자 없거나 trim 후 빈 칸이면 거부. 앞쪽 구분자만 씀.
pub fn parse_selection_key(key: &str) -> Result<SelectionKey, SelectionError> {
    let Some((raw_endpoint, raw_model)) = key.split_once(NAME_SEPARATOR) else {
        return Err(SelectionError::format(
            SelectionFormatProblem::MissingSeparator,
        ));
    };
    let endpoint = raw_endpoint.trim();
    let model = raw_model.trim();
    if endpoint.is_empty() || model.is_empty() {
        return Err(SelectionError::format(SelectionFormatProblem::EmptyPart));
    }
    Ok(SelectionKey {
        endpoint: endpoint.to_owned(),
        model: model.to_owned(),
    })
}
