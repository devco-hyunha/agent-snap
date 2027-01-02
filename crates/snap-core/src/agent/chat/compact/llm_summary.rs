//! 실제 LLM 5절 구조화 핸드오프 요약 호출 및 SJC 검증·폴백.

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::agent::chat::compact::fallback::template_summary_of;
use crate::agent::chat::compact::sjc::verify_summary_sources;
use crate::agent::chat::compact::summary::validate_summary;
use crate::agent::types::RecordedMessage;
use crate::llm::ChatMessage;
use crate::llm::ChatRequest;
use crate::llm::LlmClient;
use crate::llm::StreamReceiver;

/// LLM 요약 호출 타임아웃(초).
const SUMMARY_TIMEOUT_SECS: u64 = 30;

/// 5절 구조화 핸드오프 요약 시스템 프롬프트.
const HANDOFF_SYSTEM_PROMPT: &str = "이전 대화를 다음 5개 절 제목을 반드시 포함해 한국어로 요약하세요:\n\
## 목표\n## 결정\n## 작업 상태\n## 다음 행동\n## 관련 파일\n\
파일 경로·명령·오류 코드는 원본 대화에 나온 문자열 그대로 보존하고 없는 경로를 지어내지 마세요.";

/// 실제 LLM으로 5절 핸드오프 요약을 생성하고 템플릿·SJC 검증 실패 시 폴백 요약 반환.
pub async fn summarize_with_llm_or_fallback<C: LlmClient>(
    client: &C,
    model_id: &str,
    messages: &[RecordedMessage],
    max_tokens: u64,
    state_block: Option<&str>,
) -> (String, bool) {
    if let Some(llm_text) = call_llm_summary(client, model_id, messages).await
        && validate_summary(&llm_text).is_ok()
        && verify_summary_sources(&llm_text, messages).grounded
    {
        return (llm_text, true);
    }
    let fallback = template_summary_of(messages, max_tokens);
    let combined = match state_block {
        Some(block) if !block.is_empty() => format!("{fallback}\n\n{block}"),
        _ => fallback,
    };
    (combined, false)
}

/// LLM 스트림을 수집해 단일 요약 문자열 반환.
async fn call_llm_summary<C: LlmClient>(
    client: &C,
    model_id: &str,
    messages: &[RecordedMessage],
) -> Option<String> {
    let transcript = messages
        .iter()
        .map(|m| format!("[{:?}] {}", m.role, m.content))
        .collect::<Vec<_>>()
        .join("\n");
    let request = ChatRequest {
        model_id: model_id.to_owned(),
        messages: vec![
            ChatMessage::new("system", HANDOFF_SYSTEM_PROMPT),
            ChatMessage::new("user", &transcript),
        ],
        tools: Vec::new(),
        sampling: crate::config::types::Sampling {
            temperature: Some(0.0),
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    };
    let cancel = CancellationToken::new();
    let mut receiver = tokio::time::timeout(
        Duration::from_secs(SUMMARY_TIMEOUT_SECS),
        client.open(&request, cancel),
    )
    .await
    .ok()?
    .ok()?;
    let outcome = receiver.finish().ok()?;
    let trimmed = outcome.delta.content.trim().to_owned();
    (!trimmed.is_empty()).then_some(trimmed)
}
