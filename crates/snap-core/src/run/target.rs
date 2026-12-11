//! 단발 실행 첫 대상 고르기. 설정에서 첫 엔드포인트·첫 모델을 뽑음.

use crate::config::types::Config;
use crate::llm::SelectionTarget;

/// 설정에서 첫 엔드포인트와 그 첫 모델을 고름.
/// 목록이 비어 있으면 없음.
#[must_use]
pub fn select_first_target(config: &Config) -> Option<SelectionTarget<'_>> {
    let endpoint = config.endpoints.first()?;
    let model = endpoint.models.first()?;
    Some(SelectionTarget { endpoint, model })
}
