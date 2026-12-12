//! 재시도 래퍼 시험 재료. 래퍼 조립·난수원·시간 값·서버 조립.
//! 같은 시험 묶음의 경계·포기·취소·가리기 시험이 재사용하는 재료 파일.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Duration;

use snap_core::llm::EndpointKind;
use snap_core::llm::HttpTransport;
use snap_core::llm::RandomSource;
use snap_core::llm::RetryClient;
use snap_core::llm::RetrySettings;
use tokio::net::TcpListener;

use crate::script::ABORT_GAP;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::script::StreamStop;
use crate::server::MockServer;
use crate::stream::open::base_url;
use crate::stream::open::transport_timings;
use crate::stream::payload::FIRST_CHUNK;

/// 연결 단계가 시간 초과로 오판되지 않게 잡은 시험용 연결 한도.
pub(crate) const CONNECT: Duration = Duration::from_secs(5);

/// 시험용 헤더 대기 시간.
pub(crate) const HEADER_WAIT: Duration = Duration::from_secs(2);

/// 시험용 스트림 유휴 시간.
pub(crate) const IDLE: Duration = Duration::from_millis(120);

/// 최대 재시도 2회는 시도 3·4까지 열 수 있어 시험 상한을 4로 둠. `max_retries + 1` 셈을 그대로 따름.
pub(crate) const LIMITED_ATTEMPTS: usize = 4;

/// 정상 스트림을 연 요청 한 번.
pub(crate) const ONE_REQUEST: usize = 1;

/// 재시도 뒤에 연 요청까지 합친 수.
pub(crate) const TWO_REQUESTS: usize = 2;

/// 시험용 재시도 설정. `backoff_min` 0으로 대기 지연 제거.
pub(crate) const SETTINGS: RetrySettings = RetrySettings {
    max_retries: 2,
    backoff_min: Duration::ZERO,
    backoff_max: Duration::from_secs(1),
    retry_after_max: 60,
};

/// 고정 0 난수원. Full Jitter 대기를 0으로 고정.
#[derive(Clone, Copy)]
pub(crate) struct ZeroSource;

impl RandomSource for ZeroSource {
    fn next_inclusive(&mut self, _max: u64) -> u64 {
        0
    }
}

/// 모의 서버로 향하는 재시도 래퍼.
pub(crate) fn wrapper(
    server: &MockServer,
    settings: RetrySettings,
) -> RetryClient<HttpTransport, ZeroSource> {
    let transport = HttpTransport::with_timings(
        &base_url(server),
        EndpointKind::Openai,
        None,
        transport_timings(CONNECT, HEADER_WAIT, IDLE),
    );
    RetryClient::new(transport, settings, ZeroSource)
}

/// accept 직후 drop하는 모의 서버. accept 횟수 카운터 포함.
pub(crate) async fn dropped_connection_server() -> (SocketAddr, Arc<AtomicUsize>) {
    #[allow(clippy::expect_used)]
    {
        let any_port: SocketAddr = "127.0.0.1:0".parse().expect("test address");
        #[allow(clippy::unwrap_used)]
        let listener = TcpListener::bind(any_port).await.unwrap();
        let address = listener.local_addr().expect("listener address");
        let accepted = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&accepted);
        tokio::spawn(async move {
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    return;
                };
                counter.fetch_add(1, Ordering::Relaxed);
                drop(stream);
            }
        });
        (address, accepted)
    }
}

/// 첫 조각 뒤 Abort. 본문 끝 표시 없음.
pub(crate) fn abort_after_first_chunk() -> MockScript {
    MockScript::ok()
        .with_body(vec![
            StreamStep::chunk(FIRST_CHUNK).chunk_after(ABORT_GAP),
            StreamStep::Stop(StreamStop::Abort),
        ])
        .with_stop(StreamStop::Abort)
}
