//! 글자 반복 감시 원문 싣기 시험. 감지 시 반복이 일어난 문장 원문이 실리는지 확인.

use snap_core::monitor::Detection;
use snap_core::monitor::Monitor;
use snap_core::monitor::RULE_REPEATED_SPAN;
use snap_core::monitor::RepetitionMonitor;

use super::materials::chunk;

/// 감지 시 반복 구간과 앞뒤 문맥이 붙은 원문 조각이 실림.
#[test]
fn carries_sentence_text_with_repeat() {
    let mut monitor = RepetitionMonitor::default();
    let text = "이 문장은aaaa로 끝난다";
    let Detection::Found(hit) = monitor.on_chunk(&chunk(text)) else {
        panic!("반복 문장은 감지해야 함");
    };
    assert!(hit.evidence.contains("aaaa"), "반복 구간 포함");
    assert!(hit.evidence.contains("문장은"), "앞 문맥 포함");
    assert_eq!(hit.rule, RULE_REPEATED_SPAN);
}

/// 구분자 반복도 원문 문장 조각이 함께 실림.
#[test]
fn carries_text_for_punctuation_repeat() {
    let mut monitor = RepetitionMonitor::default();
    let text = "끝난 뒤 표가 ... ... ... 로 닫힌다";
    let Detection::Found(hit) = monitor.on_chunk(&chunk(text)) else {
        panic!("구분자 반복은 감지해야 함");
    };
    assert!(hit.evidence.contains("..."), "반복 구간 포함");
    assert!(!hit.evidence.is_empty(), "원문 조각이 비어 있지 않음");
}
