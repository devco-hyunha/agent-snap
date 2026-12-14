//! `/models` 엔드포인트 조회 목록 읽기. 설정 엔드포인트별 조회 결과를 모음.
//! 조회 전송은 02 계승 `llm::list_models`를 재사용하고, 여기서는 여러 엔드포인트를 도는 조립만 맡음.

use crate::config::SecretString;
use crate::config::types::Config;
use crate::config::types::HttpSettings;
use crate::llm::SystemRandomSource;
use crate::llm::TransportTimings;
use crate::llm::list_models;
use crate::llm::retry_settings_of;
use tokio_util::sync::CancellationToken;

/// 엔드포인트 하나분 조회 결과. 엔드포인트 이름과 받은 모델 `id` 목록.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredModels {
    /// 조회한 엔드포인트 이름.
    pub endpoint: String,

    /// 조회로 받은 모델 `id` 목록. 실패하면 빈 목록.
    pub models: Vec<String>,
}

/// 설정의 각 엔드포인트에서 모델 목록을 읽어 모음. 키는 자격 파일에 있을 때만 붙임.
/// 한 엔드포인트 조회 실패는 빈 목록으로 넘기고 다른 엔드포인트는 계속 읽음.
pub async fn discover_all(
    config: &Config,
    http: &HttpSettings,
    key: Option<&SecretString>,
    cancel: &CancellationToken,
) -> Vec<DiscoveredModels> {
    let timings = TransportTimings::from_settings(http);
    let settings = retry_settings_of(http);
    let mut found = Vec::new();
    for endpoint in &config.endpoints {
        let models = list_models(
            endpoint.base_url.expose(),
            key,
            &timings,
            &settings,
            SystemRandomSource::default(),
            cancel,
        )
        .await
        .unwrap_or_default();
        found.push(DiscoveredModels {
            endpoint: endpoint.name.clone(),
            models,
        });
    }
    found
}
