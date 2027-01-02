//! 2단 압축 파이프라인 창 판정·메시지 분할 보조 함수.

use crate::agent::types::RecordedMessage;
use crate::agent::types::Role;
use crate::session::estimate_prompt_tokens;

/// 메시지 목록의 입력 토큰 추정이 창 한도를 넘지 않는지 판별.
#[must_use]
pub(super) fn fits_window(messages: &[RecordedMessage], context_window: u64) -> bool {
    let texts: Vec<&str> = messages
        .iter()
        .map(|message| message.content.as_str())
        .collect();
    estimate_prompt_tokens(&texts) <= context_window
}

/// 백오프 기준점으로 쓰는 압축 대상 메시지 수.
#[must_use]
pub(super) const fn target_size(messages: &[RecordedMessage]) -> usize {
    messages.len()
}

/// 시스템 메시지를 뺀 압축 대상 대화 추출.
#[must_use]
pub(super) fn old_part(messages: &[RecordedMessage]) -> Vec<RecordedMessage> {
    messages
        .iter()
        .filter(|message| message.role != Role::System)
        .cloned()
        .collect()
}

/// 요약 본문을 어시스턴트 메시지로 감싼 단일 목록 생성.
#[must_use]
pub(super) fn summarized_message(summary: &str) -> Vec<RecordedMessage> {
    vec![RecordedMessage::new(Role::Assistant, summary, &[])]
}
