//! 언어 이탈 감시 원문 싣기 시험. 감지 시 비율이 넘은 줄 원문이 실리는지 확인.

use snap_core::monitor::Detection;
use snap_core::monitor::LanguageDriftMonitor;
use snap_core::monitor::Monitor;
use snap_core::monitor::RULE_LANGUAGE_DRIFT_RATIO;

use super::materials::chunk;

/// 감지하면 이탈 문자가 든 첫 줄 원문이 함께 실린다.
#[test]
fn carries_offending_line_text() {
    let mut monitor = LanguageDriftMonitor;
    let text = "short\nthis is a long english sentence without hangul that must be detected";
    let Detection::Found(hit) = monitor.on_chunk(&chunk(text)) else {
        panic!("이탈 문장은 감지해야 함");
    };
    assert_eq!(
        hit.evidence, "this is a long english sentence without hangul that must be detected",
        "이탈 줄 원문 그대로 싣음"
    );
    assert_eq!(hit.rule, RULE_LANGUAGE_DRIFT_RATIO);
}

/// 근거 값에 이탈 문자 수와 기준 문자 수를 싣는다.
#[test]
fn carries_ratio_measured_value() {
    let mut monitor = LanguageDriftMonitor;
    let text = "english words only here without any hangul character at all";
    let Detection::Found(hit) = monitor.on_chunk(&chunk(text)) else {
        panic!("이탈 문장은 감지해야 함");
    };
    let value = hit.measured.expect("근거 값 있음");
    assert!(value.contains('/'), "이탈/기준 형태: {value}");
    let (outside, measured): (usize, usize) = value
        .split_once('/')
        .map(|(left, right)| {
            (
                left.parse().expect("test parses"),
                right.parse().expect("test parses"),
            )
        })
        .expect("구분자 있음");
    assert_eq!(outside, measured, "한글이 없으면 이탈 = 기준");
}
