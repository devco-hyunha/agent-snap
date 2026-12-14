//! /compact 연결 지점 시험 공통 재료. 창 값·요약 응답·도구 결과 쌓기를 한곳에 둠.

use snap_core::agent::MessageRecord;
use snap_core::agent::chat::compact::summary::TEMPLATE_SECTIONS;

/// 창 한도를 크게 잡은 시험 값(1단 잘라내기만 타게 함).
pub(super) const BIG_WINDOW: u64 = 1_000_000;

/// 1: 요약 응답(약 15토큰)이 창을 넘어 실패 분기를 타는 값.
pub(super) const TINY_WINDOW: u64 = 1;

/// 요약을 타게 잡은 중간 창. 1단 뒤에도 긴 대화(1천자+)는 넘고,
/// 잘린 도구 결과·짧은 대화·요약만은 창 안에 들어 성공 분기를 타는 값.
pub(super) const SUMMARY_WINDOW: u64 = 100;

/// 템플릿 형식의 요약 응답.
pub(super) fn good_summary() -> String {
    let sections: Vec<String> = TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n내용"))
        .collect();
    sections.join("\n\n")
}

/// 대화에 도구 결과를 붙임. 호출 신원과 함께 도구 결과 역할을 씀.
pub(super) fn push_tool(record: &mut MessageRecord, id: &str, body: &str) {
    let call = snap_core::agent::RecordedToolCall::new(Some(id.to_owned()), "bash", "{}");
    record.push_tool_result(&call, body);
}

/// 기록 하나를 시작 상태로 채움.
/// 도구 결과(짧은 것·긴 것)와 1단 뒤에도 창을 넘는 긴 사용자 행을 섞어
/// 1단 잘라내기만으로는 창 안에 못 드는 재료를 만듦.
pub(super) fn started_record() -> MessageRecord {
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    push_tool(&mut record, "call-0", "짧은 도구 결과");
    push_tool(&mut record, "call-1", &"나".repeat(3000));
    record.push_text_tool_result("긴 대화 이어감");
    record.push_text_tool_result(&"다".repeat(2000));
    record.push_text_tool_result("후속 질문");
    record
}
