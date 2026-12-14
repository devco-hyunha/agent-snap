//! /compact 실행 조립 시험 공통 재료. 창 값·요약 응답·실행 요청 재료를 한곳에 둠.

use snap_core::agent::MessageRecord;
use snap_core::agent::chat::CompactRequest;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact::summary::TEMPLATE_SECTIONS;
use snap_core::session::RecordRedactor;

/// 요약을 타게 잡은 창. 1단 뒤에도 대화가 넘고 요약만은 창 안에 드는 값.
pub(super) const SUMMARY_WINDOW: u64 = 100;

/// 창 한도를 크게 잡은 값. 1단 잘라내기만 타게 함.
pub(super) const BIG_WINDOW: u64 = 1_000_000;

/// 템플릿 형식의 요약 응답.
pub(super) fn good_summary() -> String {
    let sections: Vec<String> = TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n내용"))
        .collect();
    sections.join("\n\n")
}

/// 요약 2단까지 타는 재료를 담은 실행 요청.
pub(super) fn summarizing_request<'a>(
    record: &'a mut MessageRecord,
    state: &'a mut AttemptState,
    registry: &'a mut ConstraintRegistry,
    redactor: &'a RecordRedactor,
) -> CompactRequest<'a> {
    CompactRequest {
        record,
        context_window: SUMMARY_WINDOW,
        state,
        registry,
        redactor,
        instructions: None,
        summarize: &|_| good_summary(),
    }
}
