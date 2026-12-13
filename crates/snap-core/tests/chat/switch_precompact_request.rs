//! 모델 교체 왕복 시험(AC 2). 교체 뒤 미리 압축한 새 창 기준 맥락으로 이어가고 대화 기록이 유지됨 확인.
//! 모의 서버에 턴마다 요청 본문을 기록시키고, 교체 뒤 요청의 모델과 메시지 기록을 단정.
//! 요청 전송은 루프 시험과 같은 모의 서버 재료(`HttpTransport`)를 재사용.

use std::path::Path;

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::agent::chat::ModelSwitch;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact::summary::TEMPLATE_SECTIONS;
use snap_core::agent::chat::handle_model_switch;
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

/// 모델 두 개(창 크기 다름)인 엔드포인트 하나인 시험용 설정.
/// 작은 창(100)은 1단만으로는 모자라 요약을 타게 만드는 값(도구 505토큰, 요약 15토큰 기준).
#[allow(clippy::expect_used)]
fn config() -> snap_core::config::Config {
    let text = r#"{
  "endpoints": [
    {
      "name": "local",
      "base_url": "http://127.0.0.1:1/v1",
      "kind": "openai",
      "models": [
        { "name": "big-window-model", "id": "big-id", "context_window": 65536 },
        { "name": "small-window-model", "id": "small-id", "context_window": 100 }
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

/// 현재 모델로 턴 하나를 보냄.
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

/// 템플릿 형식의 요약 응답.
fn good_summary() -> String {
    TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n내용"))
        .collect::<Vec<String>>()
        .join("\n\n")
}

/// 큰 창 모델 기준 대화 기록. 새 작은 창을 넘는 분량(1단 잘라내기 뒤에도 창을 넘음).
fn long_history() -> Vec<RecordedMessage> {
    let mut messages = vec![RecordedMessage::new(Role::System, "규범", &[])];
    for index in 0..6 {
        let body = format!("tool_call_id:call-{index}\n{}", "가".repeat(3000));
        messages.push(RecordedMessage::new(Role::Tool, &body, &[]));
        messages.push(RecordedMessage::new(
            Role::Assistant,
            &format!("답변{index}"),
            &[],
        ));
    }
    messages.push(RecordedMessage::new(
        Role::User,
        "미완 작업: 게이트 3종 실행",
        &[],
    ));
    messages
}

#[tokio::test]
#[allow(clippy::expect_used)]
async fn next_request_uses_new_model_window_and_history_survives() {
    // 1턴: 큰 창 모델로 긴 대화를 쌓고, 2턴: 작은 창으로 교체 → 미리 압축 → 새 창 기준 요청.
    let server = MockServer::start().await.expect("server starts");
    server.enqueue(stream_script("첫 답"));
    server.enqueue(stream_script("둘째 답"));
    let transport = HttpTransport::with_timings(
        &format!("{}/v1", server.base_url()),
        EndpointKind::Openai,
        None,
        TEST_TIMINGS,
    );

    // 첫 턴: 큰 창 모델로 보내고 기록에 남김.
    let mut current = ModelSwitch::new("big-id", "big-window-model");
    let record = long_history();
    let old_window = current.context_window();
    send_turn(&transport, current.model_id(), chat_of(&record)).await;

    // 교체: 작은 창 모델로 바꾸면 `context_window`가 새 값으로 갱신됨(결정 20).
    let config = config();
    current
        .switch_to(&config, "local/small-window-model")
        .expect("switch works");
    assert_eq!(
        current.context_window(),
        100,
        "new window replaces the old one"
    );

    // 교체 처리: 더 작은 창에 대화가 넘으므로 미리 압축을 돌림.
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let handle = handle_model_switch(
        &record,
        old_window,
        current.context_window(),
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );
    assert!(handle.attempted, "smaller window triggers pre-compaction");
    let outcome = handle.outcome.expect("compacted outcome");
    assert!(
        !outcome.summary.is_empty(),
        "the tiny window falls back to summarization"
    );

    // 두 번째 턴: 새 모델로, 압축된 맥락(요약+미완 작업)을 실어 보냄. 대화는 이어짐.
    let compressed = compressed_messages(&outcome, &record);
    send_turn(&transport, current.model_id(), chat_of(&compressed)).await;

    let requests = server.requests().snapshot();
    assert_eq!(requests.len(), 2, "two turns reach the server");
    assert_eq!(
        model_of(&server, 0),
        "big-id",
        "first turn used the original model"
    );
    assert_eq!(
        model_of(&server, 1),
        "small-id",
        "the next request uses the new model"
    );
    let second_body = requests[1].body_text();
    assert!(
        second_body.contains("미완 작업"),
        "unfinished work survives the switch compaction"
    );
    assert!(
        !second_body.contains(&"가".repeat(2000)),
        "old tool output does not reach the new window"
    );
    assert!(
        !second_body.contains(&"가".repeat(128)),
        "even the pruned tool tail does not reach the new window"
    );

    server.stop();
}

/// 기록을 요청 본문용 메시지 목록으로 옮김.
fn chat_of(messages: &[RecordedMessage]) -> Vec<ChatMessage> {
    messages.iter().map(RecordedMessage::chat_message).collect()
}

/// 압축 결과를 새 창 기준 전송 맥락으로 재조립. 시스템(지시)+요약+최근 꼬리+제약 순서.
fn compressed_messages(
    outcome: &snap_core::agent::chat::compact::types::CompactOutcome,
    record: &[RecordedMessage],
) -> Vec<RecordedMessage> {
    let mut messages: Vec<RecordedMessage> = record
        .iter()
        .filter(|message| message.role == Role::System)
        .cloned()
        .collect();
    if !outcome.summary.is_empty() {
        messages.push(RecordedMessage::new(Role::Assistant, &outcome.summary, &[]));
    }
    let tail: Vec<RecordedMessage> = record[record.len().saturating_sub(2)..].to_vec();
    messages.extend(tail);
    for text in &outcome.constraints {
        messages.push(RecordedMessage::new(Role::User, text, &[]));
    }
    messages
}
