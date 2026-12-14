//! /compact 교체 맥락 조립. 제약 재부착 행·재주입 지시·요약 행을 순서대로 실음.

use crate::agent::chat::compact::types::CompactOutcome;
use crate::agent::types::RecordedMessage;
use crate::agent::types::Role;

/// 압축 결과로 바꿀 전송 맥락을 조립함. 제약 재부착 행과 재주입 지시를 시스템 행으로 실음.
pub(super) fn replaced_messages(
    guarded: &[RecordedMessage],
    outcome: &CompactOutcome,
    reinjected: bool,
    instructions: Option<&str>,
) -> Vec<RecordedMessage> {
    // 재주입 지시 텍스트는 어림 가리기(결정 30 정본)를 다시 지나 평문으로 남지 않게 함.
    // 지시가 싣혀 있지 않은 요청이면 기록 안의 시스템 행을 지시 텍스트로 재사용(요청 앞 고정 계승).
    let reinject_text = if reinjected {
        let source = instructions
            .map(str::to_owned)
            .or_else(|| system_rows(guarded));
        source.map(|text| crate::session::redact_text(&text))
    } else {
        None
    };
    let mut messages: Vec<RecordedMessage> = outcome
        .constraints
        .iter()
        .map(|text| RecordedMessage::new(Role::System, text, &[]))
        .collect();
    if let Some(text) = reinject_text {
        messages.push(RecordedMessage::new(Role::System, &text, &[]));
    }
    // 대화 행은 잘라내기·요약이 끝난 목록을 순서대로 이어 붙임.
    // 시스템 행은 파이프라인이 이미 뺐고, 2단이 탔으면 요약 응답을 어시스턴트 행으로 새로 실음.
    if !outcome.summary.is_empty() {
        messages.push(RecordedMessage::new(Role::Assistant, &outcome.summary, &[]));
    }
    messages.extend(
        guarded
            .iter()
            .filter(|&message| message.role != Role::System)
            .cloned(),
    );
    messages
}

/// 기록 안의 시스템(지시) 행 본문을 한 문자열로 합침. 없으면 없음.
fn system_rows(guarded: &[RecordedMessage]) -> Option<String> {
    let rows: Vec<&str> = guarded
        .iter()
        .filter(|message| message.role == Role::System)
        .map(|message| message.content.as_str())
        .collect();
    if rows.is_empty() {
        None
    } else {
        Some(rows.join("\n"))
    }
}
