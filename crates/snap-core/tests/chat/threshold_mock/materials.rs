//! 임계치 모의 시험 공통 재료. 설정 문자열·대화·요약 응답·도구 결과 쌓기를 한곳에 둠.

use snap_core::agent::MessageRecord;
use snap_core::agent::chat::compact::summary::TEMPLATE_SECTIONS;
use snap_core::config::config_from_str;
use std::path::Path;

/// 시험용 창(1000토큰 규모)과 임계 퍼센트 50.
pub(super) const WINDOW_TEXT: &str = r#"{
  "endpoints": [
    { "name": "local", "base_url": "http://127.0.0.1:1/v1", "kind": "openai",
      "models": [
        { "name": "test-model", "id": "test-id", "context_window": 1000 }
      ] }
  ],
  "context": { "compact_percent": 50, "compact_tokens": 1000000 }
}"#;

/// 1단 잘라내기 뒤 대화가 들어오는 창. 요약 2단 없이 잘라내기만 타게 잡은 값.
pub(super) const STAGE_ONE_WINDOW: u64 = 1_500;

/// 설정 읽기.
#[allow(clippy::expect_used)]
pub(super) fn config() -> snap_core::config::Config {
    config_from_str(WINDOW_TEXT, Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 글자 수로 분량을 정하는 대화(4글자당 1토큰 어림).
pub(super) fn conversation(body_chars: usize) -> Vec<snap_core::agent::RecordedMessage> {
    vec![snap_core::agent::RecordedMessage::new(
        snap_core::agent::Role::User,
        &"가".repeat(body_chars),
        &[],
    )]
}

/// 템플릿 형식의 요약 응답.
pub(super) fn good_summary() -> String {
    TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n내용"))
        .collect::<Vec<String>>()
        .join("\n\n")
}

/// 도구 결과를 `role: tool`로 쌓음. 잘라내기 대상은 도구 역할 행뿐이라 신원이 필요.
pub(super) fn push_tool(record: &mut MessageRecord, id: &str, filler: &str) {
    let call = snap_core::agent::RecordedToolCall::new(Some(id.to_owned()), "bash", "{}");
    record.push_tool_result(&call, &filler.repeat(2400));
}

/// 기록 안 글자 수 총합. 압축 전후 분량을 비교하는 재료.
pub(super) fn total_chars(record: &MessageRecord) -> usize {
    record
        .messages()
        .iter()
        .map(|message| message.content.chars().count())
        .sum()
}
