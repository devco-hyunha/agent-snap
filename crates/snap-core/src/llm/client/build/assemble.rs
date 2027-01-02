//! 선택 대상·자격 키·`http` 설정으로 클라이언트를 조립함.
//! 재시도 래퍼를 씌우기만 하고 판단 로직은 고치지 않음.

use crate::config::secret_string::SecretString;
use crate::config::types::HttpSettings;
use crate::llm::client::build::bundle::ClientBundle;
use crate::llm::client::kind::EndpointKind;
use crate::llm::client::retry::RetryClient;
use crate::llm::client::selection::SelectionTarget;
use crate::llm::client::settings::retry_settings_of;
use crate::llm::client::transport::HttpTransport;
use crate::llm::retry::SystemRandomSource;

/// 선택 대상과 자격 키로 재시도 래퍼를 씌운 클라이언트를 조립함.
pub fn assemble_client(
    target: &SelectionTarget<'_>,
    key: Option<SecretString>,
    http: &HttpSettings,
) -> ClientBundle {
    let transport = HttpTransport::new(
        target.endpoint.base_url.expose(),
        endpoint_kind(target),
        key,
        http,
    )
    .with_prompt_caching(target.model.prompt_caching, Some(target.model.name.clone()));
    let client = RetryClient::new(
        transport,
        retry_settings_of(http),
        SystemRandomSource::default(),
    );
    ClientBundle {
        client,
        model_id: target.model.id.clone(),
    }
}

/// 설정 `kind` 값을 서버 형식으로 옮김.
/// 허용 목록 밖은 OpenAI 형식.
fn endpoint_kind(target: &SelectionTarget<'_>) -> EndpointKind {
    EndpointKind::from_setting(target.endpoint.kind.trim()).unwrap_or(EndpointKind::Openai)
}
