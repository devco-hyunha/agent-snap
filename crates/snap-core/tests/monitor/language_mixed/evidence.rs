//! 언어 혼합 감시 원문 싣기 시험. 감지 시 문장 원문 조각이 실리는지 확인.

use snap_core::consts::monitor::EVIDENCE_SNIPPET_MAX_CHARS;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::LanguageMixedMonitor;
use snap_core::monitor::Monitor;
use snap_core::monitor::RULE_LANGUAGE_MIX_FOREIGN_SCRIPT;

use super::materials::chunk;

/// 감지하면 원문 문장 조각이 함께 실린다. 잘린 조각이 아니라 원문 그대로.
#[test]
fn carries_original_sentence_text() {
    let mut monitor = LanguageMixedMonitor;
    let text = "이 부분은 漢字로 적힌 표제어다";
    let Detection::Found(hit) = monitor.on_chunk(&chunk(text)) else {
        panic!("한자 문장은 감지해야 함");
    };
    assert_eq!(hit.evidence, text, "문장 원문 그대로 싣음");
    assert_eq!(hit.rule, RULE_LANGUAGE_MIX_FOREIGN_SCRIPT);
}

/// 구간 앞뒤 문맥이 붙어 싣히고, 상한을 넘지 않는 한 원문 일부만 잘리지 않음.
#[test]
fn keeps_context_around_span() {
    let mut monitor = LanguageMixedMonitor;
    let text = "앞문장 日本語 뒷문장";
    let Detection::Found(hit) = monitor.on_chunk(&chunk(text)) else {
        panic!("가나 문장은 감지해야 함");
    };
    assert!(hit.evidence.contains("日本語"), "감지 문자 포함");
    assert!(
        hit.evidence.chars().count() <= EVIDENCE_SNIPPET_MAX_CHARS,
        "발췌 상한 안"
    );
    match hit.signal {
        DetectionSignal::ForeignScript { .. } => {}
        other => panic!("unexpected signal: {other:?}"),
    }
}
