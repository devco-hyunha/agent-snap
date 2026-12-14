//! `/models` 목록 조립. 설정의 모델 목록과 엔드포인트 조회 목록을 나눠 담음.
//! 조회 전송은 02 계승 `llm::list_models`가 맡고, 여기서는 두 목록을 구분해 묶기만 함.

use crate::config::types::Config;

/// 설정 모델 한 줄. 표시에는 이름과 구별자만 씀(주소·키 미포함).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigModelEntry {
    /// 소속 엔드포인트 이름.
    pub endpoint: String,

    /// 모델 이름(설정의 `name`).
    pub name: String,
}

/// `/models` 표시에 쓸 모델 목록 묶음. 설정 목록과 조회 목록을 나눠 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelListing {
    /// 설정의 엔드포인트별 모델 목록.
    pub configured: Vec<ConfigModelEntry>,

    /// 엔드포인트 조회로 받은 모델 `id` 목록. 조회 실패면 비어 있음.
    pub discovered: Vec<String>,
}

/// 설정에서 모델 목록을 뽑음. 엔드포인트 이름과 모델 이름을 순서대로 모음.
#[must_use]
pub fn config_entries(config: &Config) -> Vec<ConfigModelEntry> {
    config
        .endpoints
        .iter()
        .flat_map(|endpoint| {
            endpoint.models.iter().map(move |model| ConfigModelEntry {
                endpoint: endpoint.name.clone(),
                name: model.name.clone(),
            })
        })
        .collect()
}

/// 조회 목록을 받아 표시 묶음을 만듦. 설정 목록은 이 시점에 함께 채움.
#[must_use]
pub fn listing_of(config: &Config, discovered: Vec<String>) -> ModelListing {
    ModelListing {
        configured: config_entries(config),
        discovered,
    }
}
