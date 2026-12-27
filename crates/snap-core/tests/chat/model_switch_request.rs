//! 모델 교체 왕복 시험. 교체 뒤 다음 요청이 새 모델로 가고 대화 기록이 유지됨 확인.
//! 모의 서버에 턴마다 요청 본문을 기록시키고, 두 번째 요청의 모델과 메시지 기록을 단정(전송은 루프 시험과 같은 모의 서버 재료 재사용).

use std::path::Path;

use snap_core::agent::chat::ModelSwitch;
use snap_core::agent::chat::parse_slash_command;
use snap_core::config::config_from_str;
use snap_core::config::types::Sampling;
use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::llm::EndpointKind;
use snap_core::llm::HttpTransport;
use snap_core::llm::LlmClient;
use snap_core::llm::StreamReceiver;
use tokio_util::sync::CancellationToken;

use crate::materials::TEST_TIMINGS;
use crate::payload::data_line;
use crate::payload::delta_payload;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::script::StreamStop;
use crate::server::MockServer;

/// 모델 두 개인 엔드포인트 하나인 시험용 설정.
#[allow(clippy::expect_used)]
fn config() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "local",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai",
      "models": [
        { "name": "first-model", "id": "first-id" },
        { "name": "second-model", "id": "second-id" }
      ]
    }
  ]
}"#;
    config_from_str(text, Path::new("test-snap.jsonc")).expect("test config parses")
}

/// content 조각 원문 하나와 스트림 본문 스크립트 하나.
fn stream_script(text: &str) -> MockScript {
    let payload = delta_payload(serde_json::json!({ "content": text }));
    MockScript::ok().with_body(vec![
        StreamStep::chunk(data_line(&payload)),
        StreamStep::Stop(StreamStop::End),
    ])
}

/// 현재 모델로 턴 하나를 보냄. 기록(메시지 목록)은 그대로 넘겨 쌓인 채로 전송.
#[allow(clippy::expect_used)]
async fn send_turn(transport: &HttpTransport, model_id: &str, messages: Vec<ChatMessage>) {
    let chat = ChatRequest {
        model_id: model_id.to_owned(),
        messages,
        tools: Vec::new(),
        sampling: Sampling {
            temperature: None,
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    };
    let mut receiver = transport
        .open(&chat, CancellationToken::new())
        .await
        .expect("stream opens");
    let _ = receiver.finish().expect("stream finishes");
}

/// 요청 본문에서 모델 식별 값만 꺼냄.
#[allow(clippy::expect_used)]
fn model_of(server: &MockServer, index: usize) -> String {
    let recorded = server
        .requests()
        .snapshot()
        .get(index)
        .map(|request| request.body_text())
        .expect("mock server records the request");
    let body: serde_json::Value = serde_json::from_str(&recorded).expect("recorded body is json");
    body.get("model")
        .and_then(serde_json::Value::as_str)
        .expect("body carries the model")
        .to_owned()
}

#[tokio::test]
#[allow(clippy::expect_used)]
async fn next_request_uses_new_model_and_history_survives() {
    let server = MockServer::start().await.expect("server starts");
    server.enqueue(stream_script("첫 답"));
    server.enqueue(stream_script("둘째 답"));
    let transport = HttpTransport::with_timings(
        &format!("{}/v1", server.base_url()),
        EndpointKind::Openai,
        None,
        TEST_TIMINGS,
    );

    // 첫 턴: 첫 모델로 보내고 기록에 남김.
    let mut current = ModelSwitch::new("first-id", "first-model");
    let mut history = vec![ChatMessage {
        role: "user".to_owned(),
        content: "첫 질문".to_owned(),
        attachments: None,
    }];
    send_turn(&transport, current.model_id(), history.clone()).await;
    history.push(ChatMessage {
        role: "assistant".to_owned(),
        content: "첫 답".to_owned(),
        attachments: None,
    });

    // `/models` 목록 뒤 교체: 대화 기록은 그대로, 다음 요청 모델만 바뀜.
    let config = config();
    let command = parse_slash_command("/models").expect("models command parses");
    assert_eq!(
        command.argument, "",
        "models shows the list without an argument"
    );
    current
        .switch_to(&config, "local/second-model")
        .expect("switch works");

    // 두 번째 턴: 새 모델로, 기록(이전 턴 포함)을 실어 보냄.
    history.push(ChatMessage {
        role: "user".to_owned(),
        content: "둘째 질문".to_owned(),
        attachments: None,
    });
    send_turn(&transport, current.model_id(), history).await;

    let requests = server.requests().snapshot();
    assert_eq!(requests.len(), 2, "two turns reach the server");
    assert_eq!(
        model_of(&server, 0),
        "first-id",
        "first turn used the original model"
    );
    assert_eq!(
        model_of(&server, 1),
        "second-id",
        "the next request uses the new model"
    );
    let second_body = requests[1].body_text();
    assert!(
        second_body.contains("첫 질문") && second_body.contains("첫 답"),
        "conversation history survives the model switch"
    );

    server.stop();
}
