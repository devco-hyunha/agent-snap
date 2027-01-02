//! OpenAI 호환 스트리밍 전송. 요청·조각 읽기·취소 연결 정리.
//! reqwest 타입은 이 파일 안에서만 사용.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Instant;

use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::config::secret_string::SecretString;
use crate::config::types::HttpSettings;
use crate::llm::ChatRequest;
use crate::llm::ChunkDelta;
use crate::llm::EndpointKind;
use crate::llm::LlmClient;
use crate::llm::RestoreReceiver;
use crate::llm::TransportError;
use crate::llm::client::body::build_body_with_caching;
use crate::llm::client::known_secrets::KnownSecrets;
use crate::llm::client::open::open_stream;
use crate::llm::client::read::read_stream;
use crate::llm::client::redact::hide_stream;
use crate::llm::client::timings::TransportTimings;

/// 조각마다 부르는 델타 훅 슬롯. 전송 클론이 함께 쓰므로 잠금으로 감쌈.
type DeltaHook = Arc<Mutex<Box<dyn FnMut(&ChunkDelta) + Send>>>;

/// OpenAI 호환 엔드포인트 하나에 대한 스트리밍 전송.
/// 연결 시간은 reqwest에, 헤더 대기·스트림 유휴는 따로 잼.
#[derive(Clone)]
pub struct HttpTransport {
    /// 검증이 통과한 엔드포인트 주소. `/v1`까지 포함.
    base_url: SecretString,

    /// 요청 변환이 쓰는 서버 형식.
    kind: EndpointKind,

    /// 자격 파일에서 정한 키. 없으면 인증 헤더를 보내지 않음.
    key: Option<SecretString>,

    /// 연결·헤더 대기·스트림 유휴 시간.
    timings: TransportTimings,

    /// 조각마다 부르는 델타 훅 슬롯. 대화형 델타 표시 배선이 씀.
    /// 전송이 조각 읽기 사이에 await를 두므로 스레드 간 넘김이 허용된 콜백만 받음.
    on_delta: Option<DeltaHook>,

    /// 모델별 Prompt Caching 요청 필드 활성화 여부.
    prompt_caching: Option<bool>,

    /// OpenAI `prompt_cache_key`용 안정 식별자.
    cache_key: Option<String>,
}

impl std::fmt::Debug for HttpTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpTransport")
            .field("kind", &self.kind)
            .field("timings", &self.timings)
            .finish_non_exhaustive()
    }
}

impl HttpTransport {
    /// 조각마다 부르는 델타 훅을 얹은 전송. 대화형 델타 표시 배선이 씀.
    #[must_use]
    pub fn with_delta_hook<F>(self, on_delta: F) -> Self
    where
        F: FnMut(&ChunkDelta) + Send + 'static,
    {
        Self {
            on_delta: Some(Arc::new(Mutex::new(Box::new(on_delta)))),
            ..self
        }
    }

    /// 검증이 통과한 엔드포인트 정보로 전송 하나 만들기.
    pub fn new(
        base_url: &str,
        kind: EndpointKind,
        key: Option<SecretString>,
        settings: &HttpSettings,
    ) -> Self {
        Self::with_timings(
            base_url,
            kind,
            key,
            TransportTimings::from_settings(settings),
        )
    }

    /// 지정한 시간 값으로 전송 만들기. 시험용 짧은 값 주입 창구.
    pub fn with_timings(
        base_url: &str,
        kind: EndpointKind,
        key: Option<SecretString>,
        timings: TransportTimings,
    ) -> Self {
        Self {
            base_url: SecretString::new(base_url.to_owned()),
            kind,
            key,
            timings,
            on_delta: None,
            prompt_caching: None,
            cache_key: None,
        }
    }

    /// 모델별 Prompt Caching 옵션 및 캐시 키 설정.
    #[must_use]
    pub fn with_prompt_caching(mut self, enabled: Option<bool>, cache_key: Option<String>) -> Self {
        self.prompt_caching = enabled;
        self.cache_key = cache_key;
        self
    }

    /// 이 요청이 알고 있는 키·엔드포인트 주소.
    fn secrets(&self) -> KnownSecrets {
        KnownSecrets::new(self.key.clone(), self.base_url.expose())
    }

    /// 요청을 보내고 끝까지 읽은 수신자로 스트림을 염.
    async fn stream(
        self,
        body: Value,
        cancel: CancellationToken,
    ) -> Result<RestoreReceiver, TransportError> {
        let request_start = Instant::now();
        let secrets = self.secrets();
        let mut response = open_stream(
            self.base_url.expose(),
            self.key.as_ref(),
            &self.timings,
            &body,
            &cancel,
            &secrets,
        )
        .await?;
        let mut receiver = RestoreReceiver::new(request_start);
        // 표시 훅 슬롯이 있으면 수신자에 슬롯 참조를 넘겨 조각마다 부름.
        if let Some(on_delta) = self.on_delta {
            receiver = receiver.with_delta_hook_slot(on_delta);
        }
        let read = read_stream(&mut response, &mut receiver, &self.timings, &cancel).await;
        // 읽기가 끝나면 응답을 버려 연결을 정리함.
        drop(response);
        // 스트림 오류는 키·호스트로 한 번 더 가림.
        read.map_err(|error| hide_stream(error, &secrets))?;
        Ok(receiver)
    }
}

impl LlmClient for HttpTransport {
    type Open<'a> =
        Pin<Box<dyn Future<Output = Result<RestoreReceiver, TransportError>> + Send + 'a>>;
    type Receiver = RestoreReceiver;

    fn open(&self, request: &ChatRequest, cancel: CancellationToken) -> Self::Open<'_> {
        let body = build_body_with_caching(
            request,
            self.kind,
            self.prompt_caching,
            self.cache_key.as_deref(),
        );
        Box::pin(self.clone().stream(body, cancel))
    }
}
