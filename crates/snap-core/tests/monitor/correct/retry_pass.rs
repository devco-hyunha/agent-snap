//! 재요청 감싼기(`CorrectionRetryClient`)의 책임용 시험. 끊기 표시가 서면 상한 초과가 없을 때만
//! 이어 쓰기 요청을 보내고, 상한 초과면 재요청하지 않음과 첫 열기 실패를 그대로 내보냄을 모의 서버로 확인.

use std::sync::Arc;
use std::time::Duration;

use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::llm::EndpointKind;
use snap_core::llm::HttpTransport;
use snap_core::llm::LlmClient;
use snap_core::llm::RetryClient;
use snap_core::llm::StreamReceiver;
use snap_core::llm::TransportError;
use snap_core::llm::TransportTimings;
use snap_core::monitor::BreakFlag;
use snap_core::monitor::CorrectionRetryClient;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::LimitExceededFlag;
use tokio_util::sync::CancellationToken;

use crate::correct::materials::transport;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;

/// 대기 없이 재시도 판단이 끝나게 하는 재시도 설정.
fn retry_settings() -> snap_core::llm::RetrySettings {
    snap_core::llm::RetrySettings {
        max_retries: 0,
        backoff_min: Duration::ZERO,
        backoff_max: Duration::ZERO,
        retry_after_max: 0,
    }
}

/// 고정 0 난수원. 대기 없이 재시도 판단이 끝나게 함.
#[derive(Clone, Copy)]
struct ZeroSource;

impl snap_core::llm::RandomSource for ZeroSource {
    /// 대기 0을 돌려줌.
    fn next_inclusive(&mut self, _max: u64) -> u64 {
        0
    }
}

/// 사용자 메시지 하나만 채운 요청.
fn request() -> ChatRequest {
    ChatRequest {
        model_id: "model-id".to_owned(),
        messages: vec![ChatMessage {
            role: "user".to_owned(),
            content: "hello".to_owned(),
            attachments: None,
        }],
        tools: Vec::new(),
        sampling: snap_core::config::Sampling {
            temperature: None,
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    }
}

/// 감지 결과 하나. 언어 감시 범주로 끊기 표시를 세우는 데 씀.
fn hit() -> DetectionHit {
    DetectionHit {
        category: DetectionCategory::LanguageMix,
        signal: DetectionSignal::ForeignScript {
            start: 0,
            end: 6,
            text: "foreign".to_owned(),
        },
        evidence: "foreign text".to_owned(),
        rule: "language_mix_foreign_script".to_owned(),
        measured: None,
    }
}

/// 자동 모드 감싼기: 끊기 표시가 서고 상한 초과 표시가 없으면 이어 쓰기 요청을 보냄.
/// 프로덕션 배선과 같은 조립 순서(전송→재요청 감싼기→재시도 래퍼)를 그대로 씀.
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn wrapped_pass_reissues_request_when_break_flag_raised() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    // 첫 열기와 재요청이 각자 한 조각씩 받도록 스크립트를 두 개 넣음.
    server.enqueue(MockScript::ok().with_body(vec![StreamStep::chunk(
        "data: {\"choices\":[{\"delta\":{\"content\":\"가\"}}]}\n\n",
    )]));
    server.enqueue(MockScript::ok().with_body(vec![StreamStep::chunk(
        "data: {\"choices\":[{\"delta\":{\"content\":\"나\"}}]}\n\n",
    )]));

    let break_flag: snap_core::monitor::BreakFlagHandle = Arc::new(BreakFlag::new());
    break_flag.raise(hit());
    let pass = CorrectionRetryClient::new(
        transport(server.address()),
        break_flag,
        Arc::new(LimitExceededFlag::new()),
        snap_core::config::MonitorStrategySettings::default(),
    );
    let client = RetryClient::new(pass, retry_settings(), ZeroSource);

    // 한 번 열기에서 첫 요청과 재요청이 이어짐(감싼기가 끊고 이어 쓰기 요청을 보냄).
    let mut receiver = client
        .open(&request(), CancellationToken::new())
        .await
        .expect("test opens stream");
    let outcome = receiver.finish().expect("test finishes stream");
    assert_eq!(
        outcome.delta.content, "나",
        "재요청 응답이 마지막 결과로 옴"
    );
    assert_eq!(
        server.requests().len(),
        2,
        "서버는 첫 요청과 재요청을 모두 받음"
    );
    // 첫 요청과 재요청 본문 차이 확인: 재요청에는 교정 지시(이어 쓰기 접두)가 붙음.
    let bodies: Vec<String> = server
        .requests()
        .snapshot()
        .iter()
        .map(|request| request.body_text())
        .collect();
    assert_eq!(bodies.len(), 2, "서버 요청 본문은 두 개");
    assert_ne!(
        bodies[0], bodies[1],
        "첫 요청과 재요청 본문이 달라야 함(교정 지시·접두 차이)"
    );
    assert!(
        bodies[1].contains("assistant"),
        "재요청 본문에 어시스턴트 자리(교정 지시)가 포함됨"
    );
    server.stop();
}

/// 상한 한 곳 판정: 상한 초과 표시가 서 있으면 끊기 표시가 있어도 재요청하지 않음
/// (상한 초과 시 사용자에게 알리고 중단. 델타 감시 경로가 세운 초과 표시를 읽음).
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn wrapped_pass_skips_reissue_when_limit_raised() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok().with_body(vec![StreamStep::chunk(
        "data: {\"choices\":[{\"delta\":{\"content\":\"가\"}}]}\n\n",
    )]));

    let break_flag: snap_core::monitor::BreakFlagHandle = Arc::new(BreakFlag::new());
    break_flag.raise(hit());
    // 델타 감시 경로의 교정 루프가 상한을 넘길 때 세우는 것과 같은 초과 표시.
    let limit = Arc::new(LimitExceededFlag::new());
    limit.raise();
    let pass = CorrectionRetryClient::new(
        transport(server.address()),
        break_flag,
        limit,
        snap_core::config::MonitorStrategySettings::default(),
    );
    let client = RetryClient::new(pass, retry_settings(), ZeroSource);

    let mut receiver = client
        .open(&request(), CancellationToken::new())
        .await
        .expect("test opens stream");
    let outcome = receiver.finish().expect("test finishes stream");

    assert_eq!(outcome.delta.content, "가", "첫 열기 결과가 그대로 옴");
    assert_eq!(
        server.requests().len(),
        1,
        "상한 초과 표시가 서면 서버는 요청을 한 번만 받음"
    );
    server.stop();
}

/// 첫 열기 실패는 그대로 내보냄(재요청과 무관한 실패는 여기서 끝남).
/// 실패 지점은 환경에 따라 달라지므로 종류를 단정하지 않고 내보냄만 봄.
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn wrapped_pass_reports_first_open_error_as_is() {
    // 연결 실패 주소. 아무도 듣지 않는 포트라 첫 열기가 실패함.
    let address: std::net::SocketAddr = "127.0.0.1:1".parse().unwrap();
    let transport = HttpTransport::with_timings(
        &format!("http://{address}/v1"),
        EndpointKind::Openai,
        None,
        TransportTimings {
            connect: Duration::from_secs(1),
            header_wait: Duration::from_secs(1),
            stream_idle: Duration::from_millis(120),
        },
    );
    let break_flag: snap_core::monitor::BreakFlagHandle = Arc::new(BreakFlag::new());
    let pass = CorrectionRetryClient::new(
        transport,
        break_flag,
        Arc::new(LimitExceededFlag::new()),
        snap_core::config::MonitorStrategySettings::default(),
    );

    let error = pass
        .open(&request(), CancellationToken::new())
        .await
        .unwrap_err();

    // 감시 취소가 아닌 실패면 감싼기가 재요청하지 않고 실패를 그대로 내보냄.
    assert!(
        !matches!(error, TransportError::Cancelled),
        "첫 열기 실패는 감시 취소가 아니라 실패 오류 그대로: {error:?}"
    );
}

/// 실제 타이밍: 감시가 스트림 도중(첫 열기 중) 나면 첫 스트림을 끊고 이어 쓰기 요청을 보냄.
/// 표시를 미리 세우지 않고, 프로덕션 청크 조합이 스트림 도중에 감지를 세우는 경로를 모의 서버로 확인.
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn wrapped_pass_interrupts_stream_midway_and_reissues() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    // 첫 요청: 스트림을 열어 헤더를 바로 받고 첫 조각을 흘림. 이어서 감시 태스크가
    // 델타 사본으로 표식을 볼 시간을 주고, 그 사이 첫 열기를 끊지 않도록 표식 조각을
    // 스트림 유휴 시간(120밀리초) 안에 보냄. 재요청: 깨끗한 한 조각.
    server.enqueue(MockScript::ok().with_body(vec![
        StreamStep::chunk(
            "data: {\"choices\":[{\"delta\":{\"content\":\"가\"}}]}\n\n",
        )
        .chunk_after(Duration::from_millis(40)),
        StreamStep::chunk(
            "data: {\"choices\":[{\"delta\":{\"content\":\"나 漢字\"}}]}\n\n",
        ),
    ]));
    server.enqueue(MockScript::ok().with_body(vec![StreamStep::chunk(
        "data: {\"choices\":[{\"delta\":{\"content\":\"다\"}}]}\n\n",
    )]));

    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: snap_core::monitor::BreakFlagHandle = Arc::new(BreakFlag::new());
    // 프로덕션 배선과 같은 감시 조합(언어 혼합 감시체)을 감시 태스크로 이어 붙임.
    let mut composite = snap_core::monitor::CompositeMonitor::new();
    composite.push(snap_core::monitor::LanguageMixedMonitor);
    // 감시-교정 배선 콜백(전략 적용): 상한이 서지 않은 동안 참을 돌려 재요청을 허용.
    let wiring_handler: snap_core::monitor::CorrectionHandler = {
        let limit = Arc::clone(&limit);
        Arc::new(move |_event: &snap_core::monitor::CorrectionEvent| !limit.raised())
    };
    let wiring = snap_core::monitor::CorrectionWiring::new(
        Box::new(composite),
        snap_core::monitor::CorrectionLoop::new(
            snap_core::monitor::CorrectionMode::DetectAndCorrect,
        ),
        wiring_handler,
        Arc::clone(&limit),
        Arc::clone(&break_flag),
        Arc::new(snap_core::monitor::NoEventSink) as Arc<dyn snap_core::monitor::MonitorEventSink>,
    );
    let wire = snap_core::monitor::MonitorWire::spawn(wiring);
    // 프로덕션과 같은 조립: 전송에 델타 훅을 얹어 조각마다 감시 태스크로 넘김.
    let transport = transport(server.address()).with_delta_hook(move |chunk| {
        wire.send(chunk);
    });
    // 재요청 감싼기는 델타 감시 경로와 같은 상한 초과 표시 손을 읽는다(상한 한 곳).
    let pass = CorrectionRetryClient::new(
        transport,
        break_flag,
        limit,
        snap_core::config::MonitorStrategySettings::default(),
    );

    // 첫 열기: 스트림이 흐르는 동안 조합이 표시를 세워 첫 열기를 끊음.
    // 감싼기가 끊고 이어 쓰기 요청을 보내므로 첫 스트림은 취소되고 재요청 응답("다")으로 이어져야 함.
    // 재시도 래퍼를 두지 않고 감싼기를 직접 열어 첫 열기 취소 → 재요청 경로를 직접 봄.
    let mut receiver = pass
        .open(&request(), CancellationToken::new())
        .await
        .expect("test opens stream");
    let outcome = receiver.finish().expect("test finishes stream");
    assert_eq!(
        outcome.delta.content, "다",
        "스트림 도중 감시로 끊긴 뒤 재요청 응답이 마지막 결과로 옴"
    );
    assert_eq!(
        server.requests().len(),
        2,
        "서버는 첫 요청과 재요청을 모두 받음"
    );
    server.stop();
}
