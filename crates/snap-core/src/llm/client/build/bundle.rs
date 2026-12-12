//! 조립 결과 타입. reqwest 타입은 넣지 않음.

use crate::llm::client::retry::RetryClient;
use crate::llm::client::transport::HttpTransport;
use crate::llm::retry::SystemRandomSource;

/// 설정에서 고른 클라이언트와 서버에 보낼 모델 식별 값.
#[derive(Debug, Clone)]
pub struct ClientBundle {
    /// 재시도 래퍼가 감긴 클라이언트. 에이전트 루프는 `LlmClient`로만 씀.
    pub client: RetryClient<HttpTransport, SystemRandomSource>,

    /// 서버에 보내는 모델 식별 값. 설정 `models[].id`.
    pub model_id: String,
}
