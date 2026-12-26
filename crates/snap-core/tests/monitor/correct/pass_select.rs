//! 재요청 감싼기 선택 함수(`correction_pass`)의 책임용 시험. 참이면 감싼기가 같은 요청을 두 번 받고,
//! 거짓이면 전송 그대로라 한 번만 받음을 모의 서버로 확인. 선택 함수 자체를 직접 부르는 시험.

use std::sync::Arc;

use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::llm::LlmClient;
use snap_core::llm::StreamReceiver;
use snap_core::monitor::BreakFlag;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::LimitExceededFlag;
use tokio_util::sync::CancellationToken;

use crate::correct::materials::transport;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;

#[path = "../../../../snap-cli/src/wiring_pass.rs"]
#[allow(dead_code)] // 시험에선 선택 함수와 열거형만 쓰고 나머지는 쓰지 않음
mod wiring_pass;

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

/// 스트림 조각 하나를 흘리는 스크립트.
fn ok_script(content: &str) -> MockScript {
    MockScript::ok().with_body(vec![StreamStep::chunk(format!(
        "data: {{\"choices\":[{{\"delta\":{{\"content\":\"{content}\"}}}}]}}\n\n"
    ))])
}

/// 감지 결과 하나. 언어 감시 범주로 끊기 표시를 세우는 데 씀.
fn hit() -> snap_core::monitor::DetectionHit {
    snap_core::monitor::DetectionHit {
        category: snap_core::monitor::DetectionCategory::LanguageMix,
        signal: snap_core::monitor::DetectionSignal::ForeignScript {
            start: 0,
            end: 6,
            text: "foreign".to_owned(),
        },
        evidence: "foreign text".to_owned(),
        rule: "language_mix_foreign_script".to_owned(),
        measured: None,
    }
}

/// 자동 모드(참): 재요청 감싼기로 감싸 서버가 같은 요청을 두 번 받음.
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn correcting_true_wraps_retry_client() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    // 첫 요청과 재요청이 각자 한 조각씩 받도록 스크립트를 두 개 넣음.
    server.enqueue(ok_script("가"));
    server.enqueue(ok_script("나"));

    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: BreakFlagHandle = Arc::new(BreakFlag::new());
    break_flag.raise(hit());
    let pass = wiring_pass::correction_pass(
        true,
        transport(server.address()),
        break_flag,
        limit,
        snap_core::config::MonitorStrategySettings::default(),
    );

    // 선택 결과는 자동 모드 감싼기여야 함.
    assert!(
        matches!(pass, wiring_pass::CorrectionPass::Wrapped(_)),
        "참이면 자동 모드 감싼기로 감쌈"
    );

    let mut receiver = pass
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
    server.stop();
}

/// 그 밖 모드(거짓): 감싼기 없이 전송 그대로라 서버가 요청을 한 번만 받음.
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn correcting_false_keeps_plain_transport() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(ok_script("가"));

    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: BreakFlagHandle = Arc::new(BreakFlag::new());
    let pass = wiring_pass::correction_pass(
        false,
        transport(server.address()),
        break_flag,
        limit,
        snap_core::config::MonitorStrategySettings::default(),
    );

    // 선택 결과는 감싼기 없는 전송 그대로여야 함.
    assert!(
        matches!(pass, wiring_pass::CorrectionPass::Plain(_)),
        "거짓이면 감싼기 없이 전송 그대로"
    );

    let mut receiver = pass
        .open(&request(), CancellationToken::new())
        .await
        .expect("test opens stream");
    let outcome = receiver.finish().expect("test finishes stream");
    assert_eq!(outcome.delta.content, "가", "첫 열기 결과가 그대로 옴");
    assert_eq!(server.requests().len(), 1, "서버는 요청을 한 번만 받음");
    server.stop();
}
